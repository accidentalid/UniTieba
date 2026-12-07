//! 登录接口 `login`（POST /c/s/login，App 表单通道）。
//!
//! 请求与解析方式对照 aiotieba `api/login/_api.py`（The Unlicense）：
//! 表单 `_client_version` + `bdusstoken=<BDUSS>`，APP 盐签名；
//! 响应取 `user.id` / `user.portrait` / `user.name` 与 `anti.tbs`。
//! 注意：登录响应**不返回** STOKEN（aiotieba 的 STOKEN 来自网页登录通道），
//! 因此 `LoginResult.creds.stoken` 恒为 `None`，STOKEN 需另行通过 web 通道获取。

use serde_json::Value;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::{Credentials, SelfInfo};

/// 登录接口路径。
const PATH: &str = "/c/s/login";

/// 登录结果：凭据 + 本人信息 + tbs。
pub struct LoginResult {
    /// 登录凭据（stoken 恒为 `None`，见模块注释）。
    pub creds: Credentials,
    /// 本人用户信息。
    pub user: SelfInfo,
    /// 反 CSRF 令牌，可能缺失。
    pub tbs: Option<String>,
}

/// 用 BDUSS 换取登录态：校验凭据有效性并取回 uid / 用户名 / portrait / tbs。
///
/// 响应里没有 STOKEN，返回的 `Credentials.stoken` 为 `None`。
pub async fn login(client: &ApiClient, bduss: &str) -> Result<LoginResult, TiebaError> {
    // 先做本地格式校验：明显不合法的值不发起请求
    let creds = Credentials::new(bduss.to_owned(), None)?;
    let value = client.app_form(PATH, &build_login_form(&creds)).await?;
    let (user, tbs) = parse_login(&value)?;
    Ok(LoginResult { creds, user, tbs })
}

/// 构造登录表单（纯函数）：`_client_version` + `bdusstoken`；
/// `_client_type` 与 `sign` 由通道补上。
pub fn build_login_form(creds: &Credentials) -> Vec<(String, String)> {
    vec![
        ("_client_version".to_owned(), LATEST_VERSION.to_owned()),
        ("bdusstoken".to_owned(), creds.bduss().to_owned()),
    ]
}

/// 解析登录响应（纯函数）：成功时返回本人信息与 tbs。
///
/// 只读 `id` / `name` / `portrait` / `anti.tbs` 四个位置，
/// 其余响应字段一律忽略，凭据不会出现在解析结果之外。
pub fn parse_login(value: &Value) -> Result<(SelfInfo, Option<String>), TiebaError> {
    crate::http::check_app_error(value)?;

    let user = value
        .get("user")
        .ok_or_else(|| TiebaError::Decode("登录响应缺少 user".to_owned()))?;
    let uid = user
        .get("id")
        .and_then(json_i64)
        .ok_or_else(|| TiebaError::Decode("登录响应 user.id 缺失或无法识别".to_owned()))?;
    let name = user
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let portrait = user
        .get("portrait")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    let tbs = value
        .pointer("/anti/tbs")
        .and_then(Value::as_str)
        .map(str::to_owned);

    Ok((
        SelfInfo {
            uid,
            name,
            portrait,
        },
        tbs,
    ))
}

/// `id` 兼容数字与数字字符串两种形态（aiotieba 用 `int(...)` 转换）。
fn json_i64(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 成功响应解析() {
        let value = json!({
            "error_code": "0",
            "user": {
                "id": 12345,
                "name": "tester",
                "portrait": "tb.1.abc123",
            },
            "anti": { "tbs": "FAKE_TBS" },
        });
        let (user, tbs) = parse_login(&value).expect("应成功");
        assert_eq!(user.uid, 12345);
        assert_eq!(user.name, "tester");
        assert_eq!(user.portrait, "tb.1.abc123");
        assert_eq!(tbs.as_deref(), Some("FAKE_TBS"));
    }

    #[test]
    fn uid是数字字符串也能解析() {
        let value = json!({
            "user": { "id": "67890", "name": "n", "portrait": "p" },
            "anti": { "tbs": "FAKE_TBS" },
        });
        let (user, _) = parse_login(&value).expect("应成功");
        assert_eq!(user.uid, 67890);
    }

    #[test]
    fn tbs缺失时为空() {
        let value = json!({ "user": { "id": 1, "name": "n", "portrait": "p" } });
        let (_, tbs) = parse_login(&value).expect("应成功");
        assert_eq!(tbs, None);
    }

    #[test]
    fn error_code非0是业务错误() {
        let value = json!({ "error_code": 4, "error_msg": "凭据无效" });
        let err = parse_login(&value).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 4, .. }), "实际 {err}");
    }

    #[test]
    fn 缺user字段是响应异常() {
        let value = json!({ "error_code": 0 });
        let err = parse_login(&value).unwrap_err();
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
        let value = json!({ "error_code": 0, "user": {} });
        let err = parse_login(&value).unwrap_err();
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
    }

    /// 格式校验在发请求之前：不合法的 BDUSS 直接返回参数错误，不会触网。
    #[tokio::test]
    async fn 非法bduss被拒绝且不发起请求() {
        let client = ApiClient::new().expect("创建客户端");
        for bad in ["", "   ", "short", "abc def ghijklmnop"] {
            // LoginResult 不实现 Debug（里面带凭据），这里用 .err() 取错误
            let err = login(&client, bad).await.err().expect("应被拒绝");
            assert!(
                matches!(err, TiebaError::InvalidInput(_)),
                "{bad:?} 实际 {err}"
            );
            assert_eq!(err.kind(), "invalid_input");
        }
    }

    #[test]
    fn 登录表单只含版本号与bduss() {
        let form = build_login_form(&crate::session::test_support::fake_creds());
        let keys: Vec<&str> = form.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["_client_version", "bdusstoken"]);
        assert_eq!(form[1].1, "FAKE_BDUSS_FOR_TEST");
        // 经 App 表单通道编码后：公共参数各出现一次，签名为独立实现（Node crypto）算出的值
        let body = String::from_utf8(crate::http::sign_and_encode(&form)).expect("utf8");
        assert_eq!(body.matches("_client_version").count(), 1);
        assert_eq!(body.matches("_client_type").count(), 1);
        assert_eq!(
            body,
            "_client_version=22.15.1.0&bdusstoken=FAKE_BDUSS_FOR_TEST&_client_type=2&sign=da8b7455d0a7139dc470b9a3ba49e235"
        );
    }
}
