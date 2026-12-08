//! 帖子点赞 / 踩 / 撤销（`/c/c/agree/opAgree`）。
//!
//! 请求逐项照 TiebaDesktop `src/publics/baidu_features/tieba_apis.py::agree_thread_or_post`：
//! `tiebac.baidu.com` + APP 盐签名表单，字段是登录态的 `BDUSS` / `stoken`、`_client_type=2`、
//! 它的客户端版本号、`agree_type` / `cuid` / `obj_type` / `op_type` / `post_id` / `thread_id`、
//! 登录态的 `tbs`；经移动端请求头形态的通道发送（[`ApiClient::app_form_mobile`]：贴吧 App
//! 内嵌 WebView 的 UA + hybrid 页面头，BDUSS 与 STOKEN 同时进 Cookie）。
//! `cuid` 是设备标识，见 [`crate::device`]。
//!
//! 为什么要逐项照搬（2026-12-08 实测）：不带 `cuid`、用本项目常规请求头的版本，有没有
//! STOKEN 都被服务端以 `3280004 您操作的太频繁了` 拒绝，而收藏、关注、签到在同样的
//! 常规通道下都正常。照搬之后主题帖与楼层的赞 / 撤销都成功（计数 1 → 0）。
//!
//! 动作语义以 aiotieba 与 Oolong 一致的做法为准：`agree_type` 2 赞 / 5 踩，
//! `op_type` "0" 执行 / "1" 撤销，撤销沿用被撤销那个动作的类型（撤销赞 = 2 + 1，
//! 撤销踩 = 5 + 1）。TiebaDesktop 把取消点赞发成 5 + 1（并把 5 注成「取消点赞」），
//! 与另两家的语义不同。
//!
//! aiotieba 在这个接口的文档里另有警告：接口仍处于测试阶段，高频率调用会导致发帖秒删。
//! 前端应对点赞 / 取消点赞节流，不要连点连发。
//!
//! 响应解析对照 Oolong `core/network/agree/AgreeService.kt::AgreeResponse`：
//! 只取 `data.agree.score` 与 `data.agree.is_first_agree`，不猜其他字段。

use serde_json::Value;

use crate::consts::{CLIENT_TYPE_ANDROID, TIEBADESKTOP_CLIENT_VERSION};
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{AgreeAction, AgreeResult, AgreeTarget};

/// 接口路径。
const PATH: &str = "/c/c/agree/opAgree";

/// 点赞 / 踩 / 撤销（需登录态；游客由服务端返回未登录错误）。
/// `cuid` 是本机的设备标识（[`crate::device::random_cuid`]）。
pub async fn agree(
    client: &ApiClient,
    session: &Session,
    cuid: &str,
    target: AgreeTarget,
    action: AgreeAction,
) -> Result<AgreeResult, TiebaError> {
    let form = build_agree_form(session, cuid, target, action)?;
    let value = client
        .app_form_mobile(PATH, &form, session.creds.as_ref())
        .await?;
    parse_agree_result(&value)
}

/// `obj_type`：1 楼层 / 2 楼中楼 / 3 主题帖（对照 TiebaDesktop `OpAgreeObjectType`）。
fn obj_type(target: &AgreeTarget) -> i32 {
    match target {
        AgreeTarget::Thread { .. } => 3,
        AgreeTarget::Floor { .. } => 1,
        AgreeTarget::Comment { .. } => 2,
    }
}

/// `agree_type`：2 赞 / 5 踩（撤销沿用被撤销那个动作的类型，见模块注释）。
fn agree_type(action: AgreeAction) -> &'static str {
    match action {
        AgreeAction::Like | AgreeAction::Undo => "2",
        AgreeAction::Dislike | AgreeAction::UndoDislike => "5",
    }
}

/// `op_type`："0" 执行 / "1" 撤销（对照 aiotieba `str(int(is_undo))`）。
fn op_type(action: AgreeAction) -> &'static str {
    match action {
        AgreeAction::Like | AgreeAction::Dislike => "0",
        AgreeAction::Undo | AgreeAction::UndoDislike => "1",
    }
}

/// 目标里的（thread_id, post_id），供校验。
fn target_ids(target: &AgreeTarget) -> (i64, i64) {
    match target {
        AgreeTarget::Thread {
            thread_id,
            first_floor_pid,
        } => (*thread_id, *first_floor_pid),
        AgreeTarget::Floor { thread_id, post_id } | AgreeTarget::Comment { thread_id, post_id } => {
            (*thread_id, *post_id)
        }
    }
}

/// 构造请求表单（纯函数），字段与顺序对照 TiebaDesktop `agree_thread_or_post` 的 `payload`：
/// 登录态的 `BDUSS` / `stoken`、`_client_type` / `_client_version`、`agree_type` / `cuid` /
/// `obj_type` / `op_type` / `post_id` / `thread_id` + 登录态的 `tbs`
/// （游客没有凭据与 tbs，则这些字段都不带）。`sign` 由通道补上。
pub(crate) fn build_agree_form(
    session: &Session,
    cuid: &str,
    target: AgreeTarget,
    action: AgreeAction,
) -> Result<Vec<(String, String)>, TiebaError> {
    let (thread_id, post_id) = target_ids(&target);
    if thread_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "thread_id 必须为正数: {thread_id}"
        )));
    }
    // TiebaDesktop：点赞主题时 post_id 传首楼 pid，不能为空
    if post_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "post_id 必须为正数（主题帖传首楼 pid）: {post_id}"
        )));
    }
    let mut form = session.cred_form();
    form.extend([
        ("_client_type".to_owned(), CLIENT_TYPE_ANDROID.to_string()),
        (
            "_client_version".to_owned(),
            TIEBADESKTOP_CLIENT_VERSION.to_owned(),
        ),
        ("agree_type".to_owned(), agree_type(action).to_owned()),
        ("cuid".to_owned(), cuid.to_owned()),
        ("obj_type".to_owned(), obj_type(&target).to_string()),
        ("op_type".to_owned(), op_type(action).to_owned()),
        ("post_id".to_owned(), post_id.to_string()),
        ("thread_id".to_owned(), thread_id.to_string()),
    ]);
    form.extend(session.tbs_form());
    Ok(form)
}

/// 解析响应（纯函数）：只取 `data.agree.score` / `is_first_agree`，
/// 缺失时给默认值（Oolong 把两个位置都声明为可空）。
pub(crate) fn parse_agree_result(value: &Value) -> Result<AgreeResult, TiebaError> {
    let agree = value.pointer("/data/agree");
    let score = agree
        .and_then(|agree| super::opt_num(agree, "score"))
        .unwrap_or(0);
    // Oolong：`"1"` 表示该用户第一次对此内容点赞
    let is_first_agree = agree
        .and_then(|agree| agree.get("is_first_agree"))
        .and_then(Value::as_str)
        == Some("1");
    Ok(AgreeResult {
        score,
        is_first_agree,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    const CUID: &str = "06C7F37D41256F25FABA97B885DB6EFB|VAPUDW7TA";

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
            ..Session::default()
        }
    }

    fn pairs(form: &[(String, String)]) -> Vec<(&str, &str)> {
        form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }

    /// TiebaDesktop `payload` 的字段与顺序（它的 `cuid_galaxy2` 示例值取自 aiotieba 文档）。
    const TIEBADESKTOP_LIKE: &[(&str, &str)] = &[
        ("BDUSS", "FAKE_BDUSS_FOR_TEST"),
        ("stoken", "FAKE_STOKEN_FOR_TEST"),
        ("_client_type", "2"),
        ("_client_version", "22.10.1.0"),
        ("agree_type", "2"),
        ("cuid", CUID),
        ("obj_type", "1"),
        ("op_type", "0"),
        ("post_id", "200"),
        ("thread_id", "100"),
        ("tbs", "FAKE_TBS_FOR_TEST"),
    ];

    #[test]
    fn 赞楼层表单字段() {
        let form = build_agree_form(
            &logged_session(),
            CUID,
            AgreeTarget::Floor {
                thread_id: 100,
                post_id: 200,
            },
            AgreeAction::Like,
        )
        .expect("form");
        assert_eq!(pairs(&form), TIEBADESKTOP_LIKE);
    }

    #[test]
    fn 踩楼中楼表单字段() {
        let form = build_agree_form(
            &logged_session(),
            CUID,
            AgreeTarget::Comment {
                thread_id: 100,
                post_id: 300,
            },
            AgreeAction::Dislike,
        )
        .expect("form");
        assert_eq!(
            pairs(&form),
            vec![
                ("BDUSS", "FAKE_BDUSS_FOR_TEST"),
                ("stoken", "FAKE_STOKEN_FOR_TEST"),
                ("_client_type", "2"),
                ("_client_version", "22.10.1.0"),
                ("agree_type", "5"),
                ("cuid", CUID),
                ("obj_type", "2"),
                ("op_type", "0"),
                ("post_id", "300"),
                ("thread_id", "100"),
                ("tbs", "FAKE_TBS_FOR_TEST"),
            ]
        );
    }

    #[test]
    fn 撤销主题帖表单字段() {
        // 主题帖 obj_type=3，post_id 用首楼 pid；撤销 = op_type "1" + agree_type "2"
        let form = build_agree_form(
            &logged_session(),
            CUID,
            AgreeTarget::Thread {
                thread_id: 100,
                first_floor_pid: 111,
            },
            AgreeAction::Undo,
        )
        .expect("form");
        assert_eq!(
            pairs(&form),
            vec![
                ("BDUSS", "FAKE_BDUSS_FOR_TEST"),
                ("stoken", "FAKE_STOKEN_FOR_TEST"),
                ("_client_type", "2"),
                ("_client_version", "22.10.1.0"),
                ("agree_type", "2"),
                ("cuid", CUID),
                ("obj_type", "3"),
                ("op_type", "1"),
                ("post_id", "111"),
                ("thread_id", "100"),
                ("tbs", "FAKE_TBS_FOR_TEST"),
            ]
        );
    }

    #[test]
    fn 撤销踩表单字段() {
        // 撤销踩沿用「踩」的类型：agree_type 5 + op_type 1
        let form = build_agree_form(
            &logged_session(),
            CUID,
            AgreeTarget::Floor {
                thread_id: 100,
                post_id: 200,
            },
            AgreeAction::UndoDislike,
        )
        .expect("form");
        let form = pairs(&form);
        assert_eq!(
            form.iter()
                .find(|(k, _)| *k == "agree_type")
                .map(|(_, v)| *v),
            Some("5")
        );
        assert_eq!(
            form.iter().find(|(k, _)| *k == "op_type").map(|(_, v)| *v),
            Some("1")
        );
    }

    #[test]
    fn 游客没有凭据与tbs字段() {
        let form = build_agree_form(
            &Session::default(),
            CUID,
            AgreeTarget::Floor {
                thread_id: 1,
                post_id: 2,
            },
            AgreeAction::Like,
        )
        .expect("form");
        let form = pairs(&form);
        assert!(
            form.iter()
                .all(|(k, _)| !matches!(*k, "BDUSS" | "stoken" | "tbs"))
        );
        // 设备标识与登录态无关，照常带
        assert!(form.contains(&("cuid", CUID)));
    }

    #[test]
    fn 非法id被拒绝() {
        let session = logged_session();
        for target in [
            AgreeTarget::Thread {
                thread_id: 0,
                first_floor_pid: 1,
            },
            AgreeTarget::Floor {
                thread_id: 1,
                post_id: 0,
            },
            AgreeTarget::Comment {
                thread_id: -1,
                post_id: 2,
            },
        ] {
            assert!(
                matches!(
                    build_agree_form(&session, CUID, target, AgreeAction::Like),
                    Err(TiebaError::InvalidInput(_))
                ),
                "{target:?} 应被拒绝"
            );
        }
    }

    #[test]
    fn 解析点赞响应() {
        let value = json!({
            "error_code": 0,
            "data": {"agree": {"score": "25", "is_first_agree": "1"}}
        });
        let result = parse_agree_result(&value).unwrap();
        assert_eq!(result.score, 25);
        assert!(result.is_first_agree);
    }

    #[test]
    fn 响应字段缺失时给默认值() {
        let result = parse_agree_result(&json!({"error_code": 0})).unwrap();
        assert_eq!(result.score, 0);
        assert!(!result.is_first_agree);

        let result = parse_agree_result(&json!({"data": {"agree": {"score": 7}}})).unwrap();
        assert_eq!(result.score, 7);
        assert!(!result.is_first_agree);
    }
}
