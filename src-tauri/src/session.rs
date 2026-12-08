//! 会话状态与公共请求参数。
//!
//! 所有 protobuf 接口都应通过 [`Session::common_req`] 构造 `CommonReq`，
//! 以便集中审计 BDUSS 的去向：它只会进入请求体，绝不进入日志或错误信息。
//! [`Credentials`] / [`Session`] 的 `Debug` 输出是手写的脱敏版（只显示长度），
//! 即使被意外打印也不会泄露凭据。

use std::fmt;

use serde::Serialize;

use crate::consts::CLIENT_TYPE_ANDROID;
use crate::error::TiebaError;
use crate::proto::tb;

/// BDUSS 长度范围（实际为 192 字符，留出余量）。
const BDUSS_LEN: std::ops::RangeInclusive<usize> = 16..=512;
/// STOKEN 长度范围（通常为 32 字符，留出余量）。
const STOKEN_LEN: std::ops::RangeInclusive<usize> = 8..=128;

/// 登录凭据。BDUSS / STOKEN 等同于登录态，只允许在请求构造点使用。
///
/// 字段私有：只能经 [`Credentials::new`] 构造，保证内容一定过了格式校验
/// （Cookie 头按原文拼接，不能让空白、`;`、控制字符混进来）。
/// `Debug` 是手写的脱敏实现，不要改回派生。
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    /// 百度账号登录凭据，域 `baidu.com`。
    bduss: String,
    /// 贴吧域凭据（`tieba.baidu.com`），部分 web 通道需要。
    stoken: Option<String>,
}

impl Credentials {
    /// 用 BDUSS（和可选的 STOKEN）构造凭据，格式不合法时拒绝。
    pub fn new(bduss: String, stoken: Option<String>) -> Result<Self, TiebaError> {
        validate_bduss(&bduss)?;
        if let Some(stoken) = &stoken {
            validate_stoken(stoken)?;
        }
        Ok(Self { bduss, stoken })
    }

    /// 百度账号登录凭据。
    pub fn bduss(&self) -> &str {
        &self.bduss
    }

    /// 贴吧域凭据，没有则为 `None`。
    pub fn stoken(&self) -> Option<&str> {
        self.stoken.as_deref()
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("bduss", &Len(&self.bduss))
            .field("stoken", &self.stoken.as_deref().map(Len))
            .finish()
    }
}

/// 登录后拿到的本人用户信息。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SelfInfo {
    /// 用户 id。
    pub uid: i64,
    /// 用户名。
    pub name: String,
    /// 头像 portrait 标识（拼接 `https://himg.bdimg.com/sys/portrait/item/{portrait}.jpg` 使用）。
    pub portrait: String,
}

/// 当前会话：凭据与登录校验结果。`Default` 即游客态。
///
/// `creds` 有值但 `user` 还没有，表示「带着凭据、尚未通过登录接口校验」
/// （比如启动时断网）；判断是否登录态用 [`Session::is_logged_in`]。
/// `Debug` 是手写的脱敏实现（凭据与 tbs 只显示长度）。
#[derive(Clone, Default)]
pub struct Session {
    /// 登录凭据，`None` 为游客。
    pub creds: Option<Credentials>,
    /// 经登录接口校验过的本人信息，`None` 表示尚未校验或游客。
    pub user: Option<SelfInfo>,
    /// 反 CSRF 令牌，发帖等写操作需要。
    pub tbs: Option<String>,
}

impl Session {
    /// 构造 protobuf 接口的公共请求参数。
    ///
    /// `version` 传入接口要求的客户端版本号（大部分接口用 [`crate::consts::LATEST_VERSION`]，
    /// 个别接口必须用旧版本号）。游客时 BDUSS 为空串。
    pub fn common_req(&self, version: &str) -> tb::CommonReq {
        tb::CommonReq {
            client_type: CLIENT_TYPE_ANDROID,
            client_version: version.to_owned(),
            bduss: self.bduss().unwrap_or_default().to_owned(),
            ..tb::CommonReq::default()
        }
    }

    /// 当前会话使用的 BDUSS；游客为 `None`。
    pub fn bduss(&self) -> Option<&str> {
        self.creds.as_ref().map(Credentials::bduss)
    }

    /// 是否为登录态：拿到过本人信息才算。
    pub fn is_logged_in(&self) -> bool {
        self.user.is_some()
    }

    /// 退出登录：清空凭据、本人信息与 tbs，回到游客态。
    pub fn logout(&mut self) {
        self.creds = None;
        self.user = None;
        self.tbs = None;
    }

    /// App 表单通道的凭据表单字段：登录态带 `BDUSS`（有 `STOKEN` 也带），游客返回空
    /// （对照 Oolong `CommonParams.form` 的会话段与 TiebaDesktop 的凭据字段）。
    /// 凭据进表单只走这一处，各接口不要自己拼。
    pub(crate) fn cred_form(&self) -> Vec<(String, String)> {
        let Some(creds) = self.creds.as_ref() else {
            return Vec::new();
        };
        let mut pairs = vec![("BDUSS".to_owned(), creds.bduss().to_owned())];
        if let Some(stoken) = creds.stoken() {
            pairs.push(("stoken".to_owned(), stoken.to_owned()));
        }
        pairs
    }

    /// 登录态的 `tbs` 表单字段（写操作需要）；游客或尚未拿到 tbs 时为空。
    pub(crate) fn tbs_form(&self) -> Vec<(String, String)> {
        self.tbs
            .as_ref()
            .map(|tbs| vec![("tbs".to_owned(), tbs.clone())])
            .unwrap_or_default()
    }

    /// 登录态已校验出的 uid 的字符串形式；游客或尚未校验时为 `None`。
    pub(crate) fn uid_str(&self) -> Option<String> {
        self.user.as_ref().map(|user| user.uid.to_string())
    }

    /// 带 `stoken` 的公共参数（有 STOKEN 时才带）。
    ///
    /// 对照 Oolong `CommonParams.stokenField`：它把 stoken 作为独立部件发送，
    /// 本项目的 protobuf 通道只有一个部件，所以放进 `common.stoken`（与 TiebaDesktop 一致）。
    pub(crate) fn common_req_with_stoken(&self, version: &str) -> tb::CommonReq {
        let mut common = self.common_req(version);
        if let Some(stoken) = self.creds.as_ref().and_then(Credentials::stoken) {
            common.stoken = stoken.to_owned();
        }
        common
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("creds", &self.creds)
            .field("user", &self.user)
            .field("tbs", &self.tbs.as_deref().map(Len))
            .finish()
    }
}

/// 只显示字符串长度的 `Debug` 包装，用于脱敏。
struct Len<'a>(&'a str);

impl fmt::Debug for Len<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{} 字节>", self.0.len())
    }
}

/// 凭据的合法字符集：base64 变体（含 `~`）。
fn is_credential_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '~' | '_' | '-')
}

/// 校验 BDUSS：只允许 `[A-Za-z0-9~_-]`，长度在合理范围内。
///
/// 除了挡住明显的粘贴错误，更重要的是防止把空白、`;`、控制字符带进
/// Cookie 头（[`crate::http::cookie_header`] 按原文拼接）。
pub fn validate_bduss(bduss: &str) -> Result<(), TiebaError> {
    if bduss.is_empty() {
        return Err(TiebaError::InvalidInput("BDUSS 不能为空".to_owned()));
    }
    if !BDUSS_LEN.contains(&bduss.len()) {
        return Err(TiebaError::InvalidInput("BDUSS 长度不正确".to_owned()));
    }
    if !bduss.chars().all(is_credential_char) {
        return Err(TiebaError::InvalidInput("BDUSS 含非法字符".to_owned()));
    }
    Ok(())
}

/// 校验 STOKEN：规则同 [`validate_bduss`]，只是长度范围不同。
pub fn validate_stoken(stoken: &str) -> Result<(), TiebaError> {
    if !STOKEN_LEN.contains(&stoken.len()) {
        return Err(TiebaError::InvalidInput("STOKEN 长度不正确".to_owned()));
    }
    if !stoken.chars().all(is_credential_char) {
        return Err(TiebaError::InvalidInput("STOKEN 含非法字符".to_owned()));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::Credentials;

    /// 各模块单测共用的假凭据（不是真实 BDUSS，可以出现在断言里）。
    pub(crate) fn fake_creds() -> Credentials {
        Credentials::new(
            "FAKE_BDUSS_FOR_TEST".to_owned(),
            Some("FAKE_STOKEN_FOR_TEST".to_owned()),
        )
        .expect("假凭据应通过格式校验")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 游客common_req的bduss为空() {
        let session = Session::default();
        let req = session.common_req("22.15.1.0");
        assert_eq!(req.client_type, 2);
        assert_eq!(req.client_version, "22.15.1.0");
        assert!(req.bduss.is_empty());
        assert!(session.bduss().is_none());
        assert!(!session.is_logged_in());
    }

    #[test]
    fn 登录common_req携带bduss() {
        let session = Session {
            creds: Some(super::test_support::fake_creds()),
            ..Session::default()
        };
        let req = session.common_req("12.64.1.1");
        assert_eq!(req.bduss, "FAKE_BDUSS_FOR_TEST");
        assert_eq!(req.client_type, 2);
        assert_eq!(req.client_version, "12.64.1.1");
        // 有凭据但还没校验过本人信息，不算登录态
        assert!(!session.is_logged_in());
    }

    #[test]
    fn logout清空全部会话状态() {
        let mut session = Session {
            creds: Some(super::test_support::fake_creds()),
            user: Some(SelfInfo {
                uid: 1,
                name: "tester".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        };
        assert!(session.is_logged_in());
        session.logout();
        assert!(session.creds.is_none() && session.user.is_none() && session.tbs.is_none());
        assert!(!session.is_logged_in());
        assert!(session.common_req("1.0").bduss.is_empty());
    }

    /// 表单凭据 / tbs / uid 三个助手：登录态齐全，游客全空。
    #[test]
    fn 表单助手按会话取值() {
        let session = Session {
            creds: Some(super::test_support::fake_creds()),
            user: Some(SelfInfo {
                uid: 42,
                name: "tester".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        };
        assert_eq!(
            session.cred_form(),
            vec![
                ("BDUSS".to_owned(), "FAKE_BDUSS_FOR_TEST".to_owned()),
                ("stoken".to_owned(), "FAKE_STOKEN_FOR_TEST".to_owned()),
            ]
        );
        assert_eq!(
            session.tbs_form(),
            vec![("tbs".to_owned(), "FAKE_TBS_FOR_TEST".to_owned())]
        );
        assert_eq!(session.uid_str().as_deref(), Some("42"));

        let guest = Session::default();
        assert!(guest.cred_form().is_empty());
        assert!(guest.tbs_form().is_empty());
        assert!(guest.uid_str().is_none());
    }

    /// 只带 BDUSS 的凭据：表单与公共参数都不带 stoken。
    #[test]
    fn 没有stoken时不带该字段() {
        let session = Session {
            creds: Some(
                Credentials::new("FAKE_BDUSS_ONLY_FOR_TEST".to_owned(), None)
                    .expect("假凭据应通过格式校验"),
            ),
            ..Session::default()
        };
        assert_eq!(
            session.cred_form(),
            vec![("BDUSS".to_owned(), "FAKE_BDUSS_ONLY_FOR_TEST".to_owned())]
        );
        let common = session.common_req_with_stoken("1.0");
        assert_eq!(common.bduss, "FAKE_BDUSS_ONLY_FOR_TEST");
        assert!(common.stoken.is_empty());
    }

    /// 任何 `Debug` 输出都不得出现凭据或 tbs 的内容。
    #[test]
    fn debug输出已脱敏() {
        let creds = super::test_support::fake_creds();
        let text = format!("{creds:?}");
        assert!(!text.contains("FAKE_BDUSS_FOR_TEST"), "实际 {text}");
        assert!(!text.contains("FAKE_STOKEN_FOR_TEST"), "实际 {text}");
        assert!(text.contains("<19 字节>"), "应显示长度，实际 {text}");

        let session = Session {
            creds: Some(creds),
            user: None,
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        };
        let text = format!("{session:?}");
        assert!(!text.contains("FAKE"), "实际 {text}");
        let nested = format!("{:?}", Some(session.clone()));
        assert!(!nested.contains("FAKE"), "实际 {nested}");
    }

    #[test]
    fn 合法凭据通过校验并读取() {
        let long = "a".repeat(192);
        let creds = Credentials::new(long.clone(), Some("f".repeat(32))).expect("应合法");
        assert_eq!(creds.bduss(), long);
        assert_eq!(creds.stoken(), Some("f".repeat(32).as_str()));
        let without_stoken = Credentials::new(long, None).expect("应合法");
        assert_eq!(without_stoken.stoken(), None);
        assert!(validate_bduss("ab~_-FAKE_BDUSS_FOR_TEST").is_ok());
    }

    #[test]
    fn 非法bduss被拒绝且不回显内容() {
        let bad_values = [
            String::new(),
            "short".to_owned(),
            "a".repeat(BDUSS_LEN.end() + 1),
            "abc def ghijklmnop".to_owned(),   // 空格
            "abc;def ghijklmnop".to_owned(),   // Cookie 分隔符
            "abc\r\ndefghijklmnop".to_owned(), // 控制字符
            "FAKE_BDUSS_FOR_TEST中文".to_owned(),
        ];
        for value in bad_values {
            let err = validate_bduss(&value).expect_err("应拒绝");
            // 错误信息只会是下面三种固定文案之一，不回显凭据内容
            assert!(
                matches!(
                    err,
                    TiebaError::InvalidInput(ref message)
                        if matches!(
                            message.as_str(),
                            "BDUSS 不能为空" | "BDUSS 长度不正确" | "BDUSS 含非法字符"
                        )
                ),
                "实际 {err}"
            );
            assert!(Credentials::new(value, None).is_err(), "构造也必须被拒绝");
        }
    }

    #[test]
    fn 非法stoken被拒绝() {
        assert!(validate_stoken("short").is_err());
        assert!(validate_stoken(&"a".repeat(STOKEN_LEN.end() + 1)).is_err());
        assert!(validate_stoken("abc def ghijklmnopqrstuvwx").is_err());
        assert!(validate_stoken(&"a".repeat(32)).is_ok());
        assert!(Credentials::new("a".repeat(192), Some("bad token".to_owned())).is_err());
    }
}
