//! 浏览器登录：在内嵌网页窗口里打开百度的登录页，账号密码 / 短信 / 扫码都由百度页面
//! 自己提供；登录成功后 passport 把页面带回贴吧，这时从网页窗口的 cookie 里取出
//! BDUSS / STOKEN，经登录接口（[`crate::api::login`]）校验后写入会话。
//!
//! **来源与许可证**：移植自 NeoTieba（GPL-3.0，作者声明仅限非商业用途）：
//! - 参考库 `src-tauri/src/cookie_manager.rs`——从 cookie 里挑凭据、清理百度 cookie；
//! - 参考库 `src-tauri/src/main.rs` 的 `open_login` / `complete_login` /
//!   `finalize_closed_login` / `finish_browser_login` / `cancel_browser_login`
//!   ——登录页地址、窗口参数、基线做法、后台监视与关窗兜回，见 `commands::auth`。
//!
//! 与参考实现只有一处不同：参考库把 `{bduss, stoken}` 发给前端，由前端校验并保存；
//! 本项目规定凭据不进前端，所以 `complete_login` 在 Rust 侧校验并保存，
//! `browser-login-cookies` 的载荷是登录结果，校验不过则发 `browser-login-error`。
//!
//! 本模块只放不依赖窗口的部分（常量、cookie 的挑选与清理规则），离线可测；
//! 真正读写窗口 cookie、开关窗口在 `commands::auth`。

use std::fmt;

use tauri::webview::{Cookie, cookie::time::OffsetDateTime};
use url::Url;

use crate::error::TiebaError;
use crate::session::Credentials;

/// 登录页地址：百度账号登录页，登录成功后跳回贴吧（`u` 参数，参考库原样）。
pub const LOGIN_URL: &str = "https://passport.baidu.com/v2/?login&u=https%3A%2F%2Ftieba.baidu.com";
/// 登录窗口的标签（参考库叫 `login_window`）。
pub const WINDOW_LABEL: &str = "login-browser";
/// 登录窗口标题（参考库原样）。
pub const WINDOW_TITLE: &str = "登录百度账号";

/// 登录窗口是否停在贴吧页面上（`tieba.baidu.com` 及其子域）。
pub fn is_tieba_url(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("tieba.baidu.com")
            || host.to_ascii_lowercase().ends_with(".tieba.baidu.com")
    })
}

/// 从网页窗口 cookie 里挑出的登录凭据（BDUSS + STOKEN，缺一不可）。
///
/// 字段私有：转成正式的 [`Credentials`]（[`BrowserAuth::into_credentials`]）时才做格式校验。
/// `Debug` 是手写的脱敏实现（只显示长度），不要改回派生。
#[derive(Clone, PartialEq, Eq)]
pub struct BrowserAuth {
    bduss: String,
    stoken: String,
}

impl BrowserAuth {
    /// 转成正式凭据；格式不合法（长度、字符）时拒绝。
    pub fn into_credentials(self) -> Result<Credentials, TiebaError> {
        Credentials::new(self.bduss, Some(self.stoken))
    }
}

impl fmt::Debug for BrowserAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BrowserAuth")
            .field("bduss", &format_args!("<len {}>", self.bduss.len()))
            .field("stoken", &format_args!("<len {}>", self.stoken.len()))
            .finish()
    }
}

/// 浏览器登录流程的状态：记下打开登录窗口时 cookie 里已有的凭据（基线），
/// 以及这次流程是否已经结算（对应参考库的 `BrowserLoginState`）。
///
/// 登录窗口打开前会尽力清掉百度 cookie，但不保证清得掉：上一次的凭据若还留在里面，
/// 没有基线就会把旧会话误判成「刚刚登录」。
#[derive(Debug, Clone, Default)]
pub struct BrowserLogin {
    baseline: Option<BrowserAuth>,
    settled: bool,
}

impl BrowserLogin {
    /// 重新开始一次流程（打开登录窗口时调用）：记下基线，清除已结算标记。
    pub(crate) fn restart(&mut self, baseline: Option<BrowserAuth>) {
        self.baseline = baseline;
        self.settled = false;
    }

    /// cookie 里的凭据相对基线是否变了（自动判定「刚刚登录」的依据）。
    pub(crate) fn is_fresh(&self, auth: &BrowserAuth) -> bool {
        self.baseline.as_ref() != Some(auth)
    }

    /// 基线凭据（供关窗兜底时比对）。
    pub(crate) fn baseline(&self) -> Option<&BrowserAuth> {
        self.baseline.as_ref()
    }

    /// 这次流程是否已经结算。
    pub(crate) fn is_settled(&self) -> bool {
        self.settled
    }

    /// 标记为已结算：后台监视退出，关窗时不再去兜回凭据。
    pub(crate) fn settle(&mut self) {
        self.settled = true;
    }
}

/// 从 cookie 里挑登录凭据：未过期、路径为根的 BDUSS 与 STOKEN 必须都有。
pub fn select_auth(cookies: &[Cookie<'_>]) -> Option<BrowserAuth> {
    Some(BrowserAuth {
        bduss: select_cookie(cookies, "BDUSS")?,
        stoken: select_cookie(cookies, "STOKEN")?,
    })
}

/// 按名字挑一枚 cookie 的值：路径必须是根、不能过期；只认 `baidu.com` 与
/// `tieba.baidu.com` 两个域，贴吧域的优先于父域的（贴吧业务用贴吧域的凭据）。
fn select_cookie(cookies: &[Cookie<'_>], name: &str) -> Option<String> {
    cookies
        .iter()
        .filter(|cookie| {
            cookie.name() == name
                && !cookie.value().is_empty()
                && cookie.path().unwrap_or("/") == "/"
                && cookie
                    .expires_datetime()
                    .is_none_or(|expiry| expiry > OffsetDateTime::now_utc())
        })
        .filter_map(|cookie| {
            let priority = match cookie.domain()?.to_ascii_lowercase().as_str() {
                "tieba.baidu.com" => 2,
                "baidu.com" => 1,
                _ => return None,
            };
            Some((priority, cookie.value()))
        })
        .max_by_key(|(priority, _)| *priority)
        .map(|(_, value)| value.to_owned())
}

/// 是否百度域的 cookie（`baidu.com` 及其子域）。
pub fn is_baidu_cookie(cookie: &Cookie<'_>) -> bool {
    cookie.domain().is_some_and(|domain| {
        domain.eq_ignore_ascii_case("baidu.com")
            || domain.to_ascii_lowercase().ends_with(".baidu.com")
    })
}

/// WebView2 回报的域可能带前导点、也可能不带，两种写法都列出来：
/// 后面按域覆盖时要求 cookie 身份完全一致。
pub(crate) fn domain_variants(domain: &str) -> Vec<String> {
    let flipped = match domain.strip_prefix('.') {
        Some(stripped) if !stripped.is_empty() => stripped.to_owned(),
        Some(_) => return vec![domain.to_owned()],
        None => format!(".{domain}"),
    };
    vec![domain.to_owned(), flipped]
}

/// 给一枚 cookie 造「同身份、已过期」的替身：`delete_cookie` 匹配不上时，
/// 用替身覆盖也能把它挤掉。`cookie` 库会去掉域的前导点，所以两种写法在这里合并。
pub(crate) fn expired_twin(cookie: &Cookie<'_>) -> Vec<Cookie<'static>> {
    let mut twins: Vec<Cookie<'static>> = Vec::new();
    for domain in domain_variants(cookie.domain().unwrap_or_default()) {
        let twin = Cookie::build((cookie.name().to_owned(), cookie.value().to_owned()))
            .domain(domain)
            .path(cookie.path().unwrap_or("/").to_owned())
            .http_only(cookie.http_only().unwrap_or(false))
            .secure(cookie.secure().unwrap_or(false))
            .expires(OffsetDateTime::UNIX_EPOCH)
            .build();
        if !twins
            .iter()
            .any(|existing| existing.domain() == twin.domain())
        {
            twins.push(twin);
        }
    }
    twins
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth_cookie(name: &str, value: &str, domain: &str) -> Cookie<'static> {
        Cookie::build((name.to_owned(), value.to_owned()))
            .domain(domain.to_owned())
            .path("/")
            .http_only(true)
            .secure(true)
            .build()
    }

    /// 两个cookie：父域上的 BDUSS + STOKEN。
    fn parent_auth() -> Vec<Cookie<'static>> {
        vec![
            auth_cookie("BDUSS", "session", ".baidu.com"),
            auth_cookie("STOKEN", "token", ".baidu.com"),
        ]
    }

    #[test]
    fn 从父域读到凭据() {
        let auth = select_auth(&parent_auth()).expect("应挑到凭据");
        // 假值很短，过不了凭据格式校验，所以直接比内部字段
        assert_eq!(auth.bduss, "session");
        assert_eq!(auth.stoken, "token");
    }

    #[test]
    fn 贴吧域的凭据优先且不理会域与路径不对的cookie() {
        let mut wrong_path = auth_cookie("STOKEN", "wrong-path", "tieba.baidu.com");
        wrong_path.set_path("/other");
        let cookies = vec![
            auth_cookie("BDUSS", "parent", ".baidu.com"),
            auth_cookie("BDUSS", "tieba", "tieba.baidu.com"),
            auth_cookie("STOKEN", "token", ".baidu.com"),
            wrong_path,
            auth_cookie("BDUSS", "passport", "passport.baidu.com"),
            auth_cookie("STOKEN", "unrelated", "evilbaidu.com"),
        ];
        let auth = select_auth(&cookies).expect("应挑到凭据");
        // 父域的 BDUSS 让位给贴吧域的；路径不对的 STOKEN 不算，取父域的
        assert_eq!(auth.bduss, "tieba");
        assert_eq!(auth.stoken, "token");
    }

    #[test]
    fn bduss与stoken缺一个或已过期都不算有凭据() {
        // 只有 STOKEN
        assert!(select_auth(&[auth_cookie("STOKEN", "token", ".baidu.com")]).is_none());
        // 只有 BDUSS（参考库要求两者俱全）
        assert!(select_auth(&[auth_cookie("BDUSS", "session", ".baidu.com")]).is_none());

        // BDUSS 为空串
        let mut cookies = parent_auth();
        cookies[0] = auth_cookie("BDUSS", "", ".baidu.com");
        assert!(select_auth(&cookies).is_none());

        // 已过期
        let mut cookies = parent_auth();
        cookies[0].set_expires(OffsetDateTime::UNIX_EPOCH);
        assert!(select_auth(&cookies).is_none());
    }

    #[test]
    fn 格式不合法的cookie值转不成凭据() {
        // 含空格的 BDUSS 过不了凭据格式校验
        let cookies = vec![
            auth_cookie("BDUSS", "abc def ghijklmnop", ".baidu.com"),
            auth_cookie("STOKEN", "token-00000001", ".baidu.com"),
        ];
        let auth = select_auth(&cookies).expect("挑选阶段不看格式");
        assert!(matches!(
            auth.into_credentials(),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 调试输出不含凭据内容() {
        let auth = BrowserAuth {
            bduss: "SECRET_BDUSS_VALUE".to_owned(),
            stoken: "SECRET_STOKEN_VALUE".to_owned(),
        };
        let text = format!("{auth:?}");
        assert!(!text.contains("SECRET"), "{text}");
        assert!(text.contains("<len 18>"), "{text}");

        let mut login = BrowserLogin::default();
        login.restart(Some(auth));
        let text = format!("{login:?}");
        assert!(!text.contains("SECRET"), "{text}");
    }

    #[test]
    fn 相对基线是否有变化() {
        let fresh = BrowserAuth {
            bduss: "a".to_owned(),
            stoken: "s".to_owned(),
        };
        // 没有基线（打开窗口时是未登录）：出现凭据即算新登录
        assert!(BrowserLogin::default().is_fresh(&fresh));
        // 与基线相同：不算
        let mut login = BrowserLogin::default();
        login.restart(Some(fresh.clone()));
        assert!(!login.is_fresh(&fresh));
        assert_eq!(login.baseline(), Some(&fresh));
        // BDUSS 换了：算
        let other = BrowserAuth {
            bduss: "b".to_owned(),
            stoken: "s".to_owned(),
        };
        assert!(login.is_fresh(&other));
    }

    #[test]
    fn 结算标记随重新开始清除() {
        let mut login = BrowserLogin::default();
        assert!(!login.is_settled());
        login.settle();
        assert!(login.is_settled());
        login.restart(None);
        assert!(!login.is_settled());
    }

    #[test]
    fn 清理只认百度域() {
        assert!(is_baidu_cookie(&auth_cookie(
            "BDUSS",
            "session",
            ".baidu.com"
        )));
        assert!(is_baidu_cookie(&auth_cookie(
            "BDUSS",
            "session",
            "passport.baidu.com"
        )));
        assert!(!is_baidu_cookie(&auth_cookie(
            "BDUSS",
            "session",
            "evilbaidu.com"
        )));
        assert!(!is_baidu_cookie(&auth_cookie(
            "BDUSS",
            "session",
            "baidu.com.evil.test"
        )));
    }

    #[test]
    fn 域的两种写法都列出来() {
        assert_eq!(
            domain_variants("baidu.com"),
            vec!["baidu.com".to_owned(), ".baidu.com".to_owned()]
        );
        assert_eq!(
            domain_variants(".baidu.com"),
            vec![".baidu.com".to_owned(), "baidu.com".to_owned()]
        );
        assert_eq!(domain_variants("."), vec![".".to_owned()]);
    }

    #[test]
    fn 过期替身保留身份且已过期() {
        let mut source = auth_cookie("BDUSS", "session", "tieba.baidu.com");
        source.set_path("/w");
        let twins = expired_twin(&source);
        // cookie 库会去掉域的前导点，两种写法合并成一个
        assert_eq!(twins.len(), 1);
        let twin = &twins[0];
        assert_eq!(twin.name(), "BDUSS");
        assert_eq!(twin.value(), "session");
        assert_eq!(twin.path(), Some("/w"));
        assert!(twin.http_only().unwrap_or(false));
        assert!(twin.secure().unwrap_or(false));
        assert!(
            twin.expires_datetime()
                .is_some_and(|expiry| expiry < OffsetDateTime::now_utc())
        );
    }

    #[test]
    fn 只有贴吧域算已回到贴吧() {
        assert!(is_tieba_url(
            &Url::parse("https://tieba.baidu.com/f?kw=a").unwrap()
        ));
        assert!(is_tieba_url(
            &Url::parse("https://TIEBA.BAIDU.COM/").unwrap()
        ));
        assert!(is_tieba_url(
            &Url::parse("https://tieba.baidu.com:443/p/1").unwrap()
        ));
        assert!(is_tieba_url(
            &Url::parse("https://jump2.tieba.baidu.com/").unwrap()
        ));
        assert!(!is_tieba_url(
            &Url::parse("https://passport.baidu.com/v2/").unwrap()
        ));
        assert!(!is_tieba_url(
            &Url::parse("https://tieba.baidu.com.evil.test/").unwrap()
        ));
        assert!(!is_tieba_url(&Url::parse("https://baidu.com/").unwrap()));
        assert!(!is_tieba_url(&Url::parse("about:blank").unwrap()));
    }
}
