//! 发帖安全验证（验证码）：
//!
//! 1. **网页交互验证**（`vcode_type == "6"`，如 `tieba.baidu.com/mo/q/wise-grow-operate/aiCode`）：
//!    **移植自 Oolong `ui/captcha/CaptchaPage.kt`（GPL-3.0）**。在独立网页窗口里打开服务端
//!    下发的验证页（带当前会话的 BDUSS / STOKEN cookie），注入脚本包装页面的
//!    `XMLHttpRequest` 与 `fetch`，监视 `seccaptcha.baidu.com/v1/webapi/verint/verify`
//!    响应；当 `code == 0` 且 `data.pass` 为真 / 1 时，把 `data` 的 JSON 串作为 `vcode`
//!    回传给 Rust（经 `on_navigation` 拦截哨兵地址，不向第三方页面暴露 Tauri IPC），
//!    关窗并通知前端用 `vcode_type = "6"` 重发原请求。
//! 2. **旧式字符验证码图片**（非类型 6）：经 Rust 下载字节交前端展示，绕开 webview 跨站 ORB 拦截。
//!
//! 本模块只放不依赖窗口的纯规则与下载逻辑，配离线单测；开关窗口与写 cookie 在 `commands::posting`。

use tauri::webview::Cookie;
use url::Url;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::net;
use crate::session::Session;

/// 验证窗口标签。
pub const WINDOW_LABEL: &str = "captcha";
/// 验证窗口标题。
pub const WINDOW_TITLE: &str = "安全验证";
/// 验证结果哨兵地址前缀：注入脚本验证通过后跳到这里，由 Rust 的 `on_navigation` 拦截取参，
/// 返回 `false` 取消导航，不产生网络请求。
pub const CALLBACK_PREFIX: &str = "https://tieba.baidu.com/__unitieba_captcha_done__#";
/// 百度安全验证的校验路径（照搬 Oolong `CaptchaPage.kt::VerifyPath`）。
pub const VERIFY_PATH: &str = "seccaptcha.baidu.com/v1/webapi/verint/verify";

/// 注入到验证窗口全部 frame 的脚本（照搬 Oolong `CaptchaPage.kt::Script`）：
/// 包装 `XMLHttpRequest` 与 `fetch`，捕获验证校验接口的响应，一旦通过就经哨兵地址把原始响应
/// 转给 Rust 解析（不向第三方页面暴露任何 Tauri IPC）。
pub const BRIDGE_SCRIPT: &str = r#"(function () {
  if (window.__unitiebaCaptcha) return;
  window.__unitiebaCaptcha = true;
  var VERIFY_HOST = 'seccaptcha.baidu.com';
  var VERIFY_PREFIX = '/v1/webapi/verint/verify';
  var CALLBACK_PREFIX = 'https://tieba.baidu.com/__unitieba_captcha_done__#';
  var done = false;
  function isVerifyUrl(url) {
    try {
      var parsed = new URL(String(url), window.location.href);
      return parsed.hostname.toLowerCase() === VERIFY_HOST
        && (parsed.pathname === VERIFY_PREFIX || parsed.pathname.indexOf(VERIFY_PREFIX + '/') === 0);
    } catch (e) {
      return false;
    }
  }
  function report(url, body) {
    if (done || !url || !isVerifyUrl(url)) return;
    try {
      var json = JSON.parse(String(body));
      if (!json || json.code !== 0 || !json.data || typeof json.data !== 'object') return;
      var pass = json.data.pass;
      if (pass !== true && pass !== 1 && pass !== '1' && pass !== 'true') return;
      done = true;
      var target = CALLBACK_PREFIX + encodeURIComponent(JSON.stringify(json.data));
      try { (window.top || window).location.replace(target); } catch (e) { window.location.replace(target); }
    } catch (e) {}
  }
  var open = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (method, url) {
    this.__utUrl = String(url);
    return open.apply(this, arguments);
  };
  var send = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function () {
    var xhr = this;
    xhr.addEventListener('load', function () {
      try { report(xhr.responseURL || xhr.__utUrl || '', xhr.responseText); } catch (e) {}
    });
    return send.apply(this, arguments);
  };
  if (window.fetch) {
    var fetch0 = window.fetch;
    window.fetch = function () {
      return fetch0.apply(this, arguments).then(function (response) {
        try {
          var url = response.url;
          response.clone().text().then(function (text) { report(url, text); });
        } catch (e) {}
        return response;
      });
    };
  }
})();"#;

/// 校验验证码地址（网页或图片通用）：只允许 http / https、百度系域名（`baidu.com` 或 `*.baidu.com`），
/// 且必须过 [`net::validate_url`]。相对地址按贴吧主站补全。
pub fn captcha_url(raw: &str) -> Result<Url, TiebaError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(TiebaError::InvalidInput("验证码地址为空".to_owned()));
    }
    let absolute = if trimmed.starts_with("//") {
        format!("https:{trimmed}")
    } else if trimmed.starts_with('/') {
        format!("https://tieba.baidu.com{trimmed}")
    } else {
        trimmed.to_owned()
    };
    let url = net::validate_url(&absolute)?;
    let Some(url::Host::Domain(domain)) = url.host() else {
        return Err(TiebaError::InvalidUrl("验证码地址缺少主机".to_owned()));
    };
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    if domain != "baidu.com" && !domain.ends_with(".baidu.com") {
        return Err(TiebaError::InvalidUrl(
            "验证码地址不在允许的域名下".to_owned(),
        ));
    }
    Ok(url)
}

/// 校验验证接口响应里的 `data` JSON 对象（对照 Oolong `CaptchaPage.kt::captchaPassed`）：
/// 必须是 JSON 对象且 `pass` 为 `true` / `1` / `"1"` / `"true"`。
pub fn validate_passed_data(raw: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = value.as_object()?;
    let pass = obj.get("pass")?;
    let ok = pass.as_bool() == Some(true)
        || pass.as_i64() == Some(1)
        || matches!(pass.as_str(), Some("1" | "true"));
    ok.then(|| value.to_string())
}

/// 解析验证接口完整响应体（对照 Oolong `CaptchaPage.kt::captchaPassed`）：
/// `code == 0` 且 `data` 通过 [`validate_passed_data`]。
pub fn parse_captcha_passed(body: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    if value.get("code")?.as_i64()? != 0 {
        return None;
    }
    let data = value.get("data")?.to_string();
    validate_passed_data(&data)
}

/// 从 `on_navigation` 拦截到的地址里提取通过的 `vcode`（`data` 的 JSON 串）。
/// 非哨兵地址返回 `None`。
pub fn extract_callback_vcode(url: &Url) -> Option<String> {
    let encoded = url.as_str().strip_prefix(CALLBACK_PREFIX)?;
    let decoded = percent_decode(encoded)?;
    validate_passed_data(&decoded)
}

fn matches_domain_suffix(domain: &str, suffix: &str) -> bool {
    domain == suffix
        || (domain.len() > suffix.len()
            && domain.ends_with(suffix)
            && domain.as_bytes()[domain.len() - suffix.len() - 1] == b'.')
}

fn is_allowed_captcha_host(domain: &str) -> bool {
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    matches_domain_suffix(&domain, "baidu.com")
        || matches_domain_suffix(&domain, "bdstatic.com")
        || matches_domain_suffix(&domain, "bdimg.com")
        || matches_domain_suffix(&domain, "bcebos.com")
}

/// 验证窗口里允许导航到的地址：空白页与百度系 / 静态资源 CDN 的 http / https 地址。
pub fn is_allowed_navigation(url: &Url) -> bool {
    if url.as_str() == "about:blank" {
        return true;
    }
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    match url.host() {
        Some(url::Host::Domain(domain)) => is_allowed_captcha_host(domain),
        _ => false,
    }
}

/// 按当前会话构造要写入验证窗口的 cookie（对照 Oolong `BaiduCookies.seed`）：
/// BDUSS 放 `.baidu.com`，STOKEN 放 `tieba.baidu.com`。
pub fn session_cookies(session: &Session) -> Vec<Cookie<'static>> {
    let Some(creds) = &session.creds else {
        return Vec::new();
    };
    let mut cookies = vec![
        Cookie::build(("BDUSS", creds.bduss().to_owned()))
            .domain(".baidu.com")
            .path("/")
            .http_only(true)
            .build(),
    ];
    if let Some(stoken) = creds.stoken() {
        cookies.push(
            Cookie::build(("STOKEN", stoken.to_owned()))
                .domain("tieba.baidu.com")
                .path("/")
                .http_only(true)
                .build(),
        );
    }
    cookies
}

/// 下载旧式字符验证码图片的字节。
pub async fn fetch_captcha_image(client: &ApiClient, raw_url: &str) -> Result<Vec<u8>, TiebaError> {
    let url = captcha_url(raw_url)?;
    let bytes = client.get_bytes(url.as_str()).await?;
    if bytes.is_empty() {
        return Err(TiebaError::Decode("验证码图片为空".to_owned()));
    }
    Ok(bytes.to_vec())
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = hex_val(*bytes.get(i + 1)?)?;
            let lo = hex_val(*bytes.get(i + 2)?)?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 百度域名下的地址放行() {
        let url = captcha_url(
            "http://tieba.baidu.com/mo/q/wise-grow-operate/aiCode?sub_id=tb_client_thread_bfe&ext=abc",
        )
        .expect("应放行");
        assert_eq!(url.host_str(), Some("tieba.baidu.com"));
        assert!(captcha_url("https://passport.baidu.com/cgi-bin/genimage?FAKE").is_ok());
        assert!(captcha_url("https://baidu.com/x.png").is_ok());
    }

    #[test]
    fn 相对地址按贴吧主站补全() {
        let url = captcha_url("/cgi-bin/genimage?FAKE").expect("应放行");
        assert_eq!(
            url.as_str(),
            "https://tieba.baidu.com/cgi-bin/genimage?FAKE"
        );
        let url = captcha_url("//tieba.baidu.com/genimage?FAKE").expect("应放行");
        assert_eq!(url.as_str(), "https://tieba.baidu.com/genimage?FAKE");
    }

    #[test]
    fn 非百度域名被拒() {
        // 后缀相似但不是子域的一律拒掉
        assert!(captcha_url("http://evilbaidu.com/a.png").is_err());
        assert!(captcha_url("http://evil-baidu.com/a.png").is_err());
        assert!(captcha_url("http://baidu.com.evil.example/a.png").is_err());
        assert!(captcha_url("http://example.com/tieba.baidu.com/a.png").is_err());
        assert!(captcha_url("https://tieba.baidu.com.evil.example/a.png").is_err());
    }

    #[test]
    fn 内网环回与非http协议被拒() {
        assert!(captcha_url("http://127.0.0.1/a.png").is_err());
        assert!(captcha_url("http://localhost/a.png").is_err());
        assert!(captcha_url("file:///etc/passwd").is_err());
        assert!(captcha_url("javascript:alert(1)").is_err());
        assert!(captcha_url("http://10.0.0.1/a.png").is_err());
    }

    #[test]
    fn 空地址被拒() {
        assert!(captcha_url("").is_err());
        assert!(captcha_url("   ").is_err());
    }

    #[test]
    fn 解析验证通过与未通过响应() {
        assert!(
            parse_captcha_passed(r#"{"code":0,"data":{"pass":true,"tk":"abc"}}"#)
                .is_some_and(|s| s.contains(r#""tk":"abc""#))
        );
        assert!(parse_captcha_passed(r#"{"code":0,"data":{"pass":1,"tk":"x"}}"#).is_some());
        assert!(parse_captcha_passed(r#"{"code":0,"data":{"pass":false}}"#).is_none());
        assert!(parse_captcha_passed(r#"{"code":1,"data":{"pass":true}}"#).is_none());
        assert!(parse_captcha_passed("not json").is_none());
    }

    #[test]
    fn 提取哨兵回调里的vcode() {
        let raw = format!("{CALLBACK_PREFIX}%7B%22pass%22%3Atrue%2C%22tk%22%3A%22ok%22%7D");
        let url = Url::parse(&raw).expect("valid url");
        let vcode = extract_callback_vcode(&url).expect("应提取出 vcode");
        assert!(vcode.contains(r#""pass":true"#));
        assert!(vcode.contains(r#""tk":"ok""#));

        // 未通过的 data 不认
        let denied = Url::parse(&format!("{CALLBACK_PREFIX}%7B%22pass%22%3Afalse%7D")).unwrap();
        assert!(extract_callback_vcode(&denied).is_none());

        // 普通贴吧页不是回调
        let normal = Url::parse("https://tieba.baidu.com/").unwrap();
        assert!(extract_callback_vcode(&normal).is_none());
    }

    #[test]
    fn 验证窗口导航只放行空白页与百度系域名() {
        assert!(is_allowed_navigation(&Url::parse("about:blank").unwrap()));
        assert!(is_allowed_navigation(
            &Url::parse("https://tieba.baidu.com/mo/q/wise-grow-operate/aiCode").unwrap()
        ));
        assert!(is_allowed_navigation(
            &Url::parse("https://seccaptcha.baidu.com/v1/webapi/verint/verify").unwrap()
        ));
        assert!(is_allowed_navigation(
            &Url::parse("https://tb1.bdstatic.com/tb/static-common/widget.js").unwrap()
        ));

        assert!(!is_allowed_navigation(
            &Url::parse("https://evil.example/phish").unwrap()
        ));
        assert!(!is_allowed_navigation(
            &Url::parse("https://baidu.com.evil.example/x").unwrap()
        ));
        assert!(!is_allowed_navigation(
            &Url::parse("http://127.0.0.1:8080/").unwrap()
        ));
        assert!(!is_allowed_navigation(
            &Url::parse("file:///C:/Windows/win.ini").unwrap()
        ));
        assert!(!is_allowed_navigation(
            &Url::parse("javascript:alert(1)").unwrap()
        ));
    }
}
