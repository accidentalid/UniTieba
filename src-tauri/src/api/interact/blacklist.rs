//! 用户拉黑 / 取消拉黑与拉黑状态查询。
//!
//! - 设置拉黑 `/c/c/user/setUserBlack`（protobuf 通道，cmd 309697）：aiotieba
//!   `api/set_blacklist/_api.py` + `client.py::set_blacklist` + `enums.BlacklistType`
//!   原样移植。`perm_list` 的取值语义照 aiotieba：**1 = 禁止，2 = 允许**
//!   （Oolong 的同名表单接口用 1/0，两处不一致，取测试更充分的 aiotieba 版；
//!   全部为「允许」即取消拉黑）。注意 aiotieba 的 `block` / `unblock`
//!   （`c/c/bawu/commitprison`）是吧务封禁接口，不属于用户拉黑，不在本模块。
//! - 查询拉黑状态 `c/u/user/getUserBlackInfo`：Oolong `UserRemoteDataSource::blackInfo`
//!   走 App 盐签名表单（`black_uid`），响应 `perm_list: {follow, interact, chat}`，
//!   各项 **等于 1 才表示已禁止**（Oolong `UserRepository.kt`：`permissions.follow == "1"`）。
//!   这里不按「非 0 即禁止」解析：设置侧用的是 aiotieba 的 1 = 禁止 / 2 = 允许，
//!   服务端若按同一编码回 2，非 0 判法会把「允许」误判成已禁止，而等于 1 在两种编码下都对。
//!   避免为此新增 proto 文件，未取 TiebaDesktop 的 protobuf 版
//!   （cmd 309698，proto 不在本仓库）。

use prost::Message;
use serde_json::Value;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

use super::{BlacklistPermissions, send_app_signed};

/// setUserBlack 的命令号（aiotieba `CMD = 309697`）。
const SET_BLACK_CMD: u32 = 309697;
/// setUserBlack 的接口路径。
const SET_BLACK_PATH: &str = "/c/c/user/setUserBlack";
/// 拉黑状态查询的接口路径。
const INFO_PATH: &str = "/c/u/user/getUserBlackInfo";

/// 设置对某用户的拉黑范围（需登录态）。三项全为 `false` 即取消拉黑。
pub async fn set_blacklist(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    permissions: BlacklistPermissions,
) -> Result<super::WriteResult, TiebaError> {
    let req = build_set_black_request(session, uid, permissions)?;
    let bytes = client
        .proto(SET_BLACK_CMD, SET_BLACK_PATH, req.encode_to_vec())
        .await?;
    let res = tb::SetUserBlackResIdl::decode(&bytes[..])
        .map_err(|err| TiebaError::Decode(format!("SetUserBlackResIdl: {err}")))?;
    if let Some(error) = res.error {
        error.ensure_ok()?;
    }
    Ok(super::WriteResult {})
}

/// 查询对某用户的拉黑状态（需登录态）：各项 `true` 表示已禁止。
pub async fn get_black_info(
    client: &ApiClient,
    session: &Session,
    uid: i64,
) -> Result<BlacklistPermissions, TiebaError> {
    let form = build_black_info_form(session, uid)?;
    let value = send_app_signed(client, INFO_PATH, &form).await?;
    parse_black_info(&value)
}

/// `perm_list` 取值：aiotieba 语义 1 = 禁止，2 = 允许。
fn perm_flag(barred: bool) -> i32 {
    if barred { 1 } else { 2 }
}

/// 构造 setUserBlack 请求（纯函数），字段对照 aiotieba `pack_proto`。
pub(crate) fn build_set_black_request(
    session: &Session,
    uid: i64,
    permissions: BlacklistPermissions,
) -> Result<tb::SetUserBlackReqIdl, TiebaError> {
    if uid <= 0 {
        return Err(TiebaError::InvalidInput(format!("uid 必须为正数: {uid}")));
    }
    Ok(tb::SetUserBlackReqIdl {
        data: Some(tb::set_user_black_req_idl::DataReq {
            common: Some(session.common_req(LATEST_VERSION)),
            black_uid: uid,
            perm_list: Some(tb::set_user_black_req_idl::data_req::PermissionList {
                follow: perm_flag(permissions.follow),
                interact: perm_flag(permissions.interact),
                chat: perm_flag(permissions.chat),
            }),
        }),
    })
}

/// 构造拉黑状态查询表单（纯函数）：凭据 + `black_uid`。
pub(crate) fn build_black_info_form(
    session: &Session,
    uid: i64,
) -> Result<Vec<(String, String)>, TiebaError> {
    if uid <= 0 {
        return Err(TiebaError::InvalidInput(format!("uid 必须为正数: {uid}")));
    }
    let mut form = session.cred_form();
    form.push(("black_uid".to_owned(), uid.to_string()));
    Ok(form)
}

/// 解析拉黑状态响应（纯函数）：`perm_list` 各项等于 1（数字或字符串）才算禁止，
/// 缺失或其余取值视为未禁止（Oolong：`.permissions ?: BlackPermissions()`）。
pub(crate) fn parse_black_info(value: &Value) -> Result<BlacklistPermissions, TiebaError> {
    let perm_list = value.get("perm_list");
    let barred = |key: &str| perm_list.is_some_and(|perm| is_forbidden(perm.get(key)));
    Ok(BlacklistPermissions {
        follow: barred("follow"),
        interact: barred("interact"),
        chat: barred("chat"),
    })
}

/// 拉黑状态的一项是否为「禁止」：只认 1（字符串 `"1"` 或数字 1）。
fn is_forbidden(raw: Option<&Value>) -> bool {
    match raw {
        Some(Value::String(text)) => text.trim() == "1",
        Some(Value::Number(number)) => number.as_i64() == Some(1),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            ..Session::default()
        }
    }

    #[test]
    fn perm取值是1或2() {
        assert_eq!(perm_flag(true), 1);
        assert_eq!(perm_flag(false), 2);
    }

    #[test]
    fn 构造set_black请求() {
        let session = logged_session();
        let req = build_set_black_request(
            &session,
            12345,
            BlacklistPermissions {
                follow: true,
                interact: false,
                chat: true,
            },
        )
        .expect("req");
        let data = req.data.as_ref().expect("data");
        assert_eq!(data.black_uid, 12345);
        // BDUSS 经 common_req 进请求体（游客为空串）
        assert_eq!(
            data.common.as_ref().expect("common").bduss,
            "FAKE_BDUSS_FOR_TEST"
        );
        let perm = data.perm_list.as_ref().expect("perm_list");
        assert_eq!(perm.follow, 1);
        assert_eq!(perm.interact, 2);
        assert_eq!(perm.chat, 1);
    }

    #[test]
    fn 取消拉黑全部为允许() {
        let req =
            build_set_black_request(&logged_session(), 12345, BlacklistPermissions::default())
                .expect("req");
        let perm = req
            .data
            .as_ref()
            .expect("data")
            .perm_list
            .as_ref()
            .expect("perm_list");
        assert_eq!((perm.follow, perm.interact, perm.chat), (2, 2, 2));
    }

    #[test]
    fn 非法uid被拒绝() {
        let session = logged_session();
        assert!(matches!(
            build_set_black_request(&session, 0, BlacklistPermissions::default()),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_black_info_form(&session, -1),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 拉黑状态查询表单字段() {
        let form = build_black_info_form(&logged_session(), 12345).expect("form");
        assert_eq!(
            form,
            vec![
                ("BDUSS".to_owned(), "FAKE_BDUSS_FOR_TEST".to_owned()),
                ("stoken".to_owned(), "FAKE_STOKEN_FOR_TEST".to_owned()),
                ("black_uid".to_owned(), "12345".to_owned()),
            ]
        );
    }

    #[test]
    fn 解析拉黑状态() {
        let value = json!({"perm_list": {"follow": "1", "interact": "0", "chat": ""}});
        let perms = parse_black_info(&value).unwrap();
        assert!(perms.follow);
        assert!(!perms.interact);
        assert!(!perms.chat);
        // perm_list 缺失时全部未禁止（Oolong 的默认行为）
        let perms = parse_black_info(&json!({})).unwrap();
        assert!(!perms.follow && !perms.interact && !perms.chat);
        // 数字 1 与字符串 "1" 都算禁止
        let perms = parse_black_info(&json!({"perm_list": {"follow": 1}})).unwrap();
        assert!(perms.follow);
        // 取值为 2（设置侧的「允许」）或其余非 0 值都不算禁止：只有等于 1 才是
        for other in [json!(2), json!("2"), json!("01"), json!(-1)] {
            let perms =
                parse_black_info(&json!({"perm_list": {"follow": other, "chat": "1"}})).unwrap();
            assert!(!perms.follow, "取值 {other} 不应算禁止");
            assert!(perms.chat);
        }
    }
}
