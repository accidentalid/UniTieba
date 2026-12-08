//! 帖子点赞 / 踩 / 撤销（`/c/c/agree/opAgree`，App 盐签名表单通道）。
//!
//! 请求照 TiebaDesktop `src/publics/baidu_features/tieba_apis.py::agree_thread_or_post`
//! 与 Oolong `core/network/agree/AgreeRemoteDataSource.kt` 的形态：凭据与 `tbs` 放在表单里，
//! `obj_type` 区分主题帖（3）/ 楼层（1）/ 楼中楼（2）。对照 aiotieba
//! `src/aiotieba/api/agree/_api.py`：同接口的字段名是 `content_type`，不带 `tbs`，
//! 走 PC 盐签名 + Cookie 的通道。动作语义以 aiotieba 与 Oolong 一致的做法为准：
//! `agree_type` 2 赞 / 5 踩，`op_type` "0" 执行 / "1" 撤销，撤销沿用被撤销那个动作的类型
//! （撤销赞 = 2 + 1，撤销踩 = 5 + 1）。TiebaDesktop 把取消点赞发成 5 + 1（并把 5 注成
//! 「取消点赞」），与另两家的语义不同，本模块不采用。
//!
//! **尚未实测通过**（2026-12-08）：只带 BDUSS、不带 STOKEN 的会话下，两种形态
//! （PC 盐签名 + Cookie、`content_type`；APP 盐签名 + 表单凭据、`obj_type`）都被服务端以
//! `3280004 您操作的太频繁了` 拒绝，而同样只带 BDUSS 的收藏、关注、签到都成功。
//! 原因未定位。本模块与两个参考客户端的已知差异：
//! - STOKEN：TiebaDesktop 把 BDUSS + STOKEN 同时放进 Cookie 与表单；Oolong 登录态的表单
//!   也带 STOKEN。本项目只把 STOKEN 发给 `tieba.baidu.com`（与 aiotieba 同规则），
//!   所以 aiotieba 形态（纯 Cookie）拿到 STOKEN 后也不会有任何变化，只有本模块这一版
//!   （表单里的 `stoken`）会带上它；
//! - `sig` 与设备参数：Oolong 的 `opAgree` 带 `sig`（`withSig = true`）和全套设备参数，
//!   TiebaDesktop 带 `cuid` 并用移动端 UA；本项目不仿造这些；
//! - 主题帖的 `post_id`：aiotieba 传 0，TiebaDesktop / Oolong 传首楼 pid（本模块取后者）。
//!
//! 拿到 STOKEN 后先复测本模块这一版；仍被拒再逐项比对上面的差异。
//!
//! aiotieba 在这个接口的文档里另有警告：接口仍处于测试阶段，高频率调用会导致发帖秒删。
//! 前端应对点赞 / 取消点赞节流，不要连点连发。
//!
//! 响应解析对照 Oolong `core/network/agree/AgreeService.kt::AgreeResponse`：
//! 只取 `data.agree.score` 与 `data.agree.is_first_agree`，不猜其他字段。

use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{AgreeAction, AgreeResult, AgreeTarget, send_app_signed};

/// 接口路径。
const PATH: &str = "/c/c/agree/opAgree";

/// 点赞 / 踩 / 撤销（需登录态；游客由服务端返回未登录错误）。
pub async fn agree(
    client: &ApiClient,
    session: &Session,
    target: AgreeTarget,
    action: AgreeAction,
) -> Result<AgreeResult, TiebaError> {
    let form = build_agree_form(session, target, action)?;
    let value = send_app_signed(client, PATH, &form).await?;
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

/// 构造请求表单（纯函数）：登录态的 `BDUSS` / `STOKEN`，然后是
/// `agree_type` / `obj_type` / `op_type` / `post_id` / `thread_id` + 登录态的 `tbs`
/// （游客没有凭据与 tbs，则这些字段都不带）。
///
/// `_client_type` / `_client_version` / `sign` 由通道补上。
pub(crate) fn build_agree_form(
    session: &Session,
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
        ("agree_type".to_owned(), agree_type(action).to_owned()),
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

    #[test]
    fn 赞楼层表单字段() {
        let form = build_agree_form(
            &logged_session(),
            AgreeTarget::Floor {
                thread_id: 100,
                post_id: 200,
            },
            AgreeAction::Like,
        )
        .expect("form");
        assert_eq!(
            pairs(&form),
            vec![
                ("BDUSS", "FAKE_BDUSS_FOR_TEST"),
                ("stoken", "FAKE_STOKEN_FOR_TEST"),
                ("agree_type", "2"),
                ("obj_type", "1"),
                ("op_type", "0"),
                ("post_id", "200"),
                ("thread_id", "100"),
                ("tbs", "FAKE_TBS_FOR_TEST"),
            ]
        );
    }

    #[test]
    fn 踩楼中楼表单字段() {
        let form = build_agree_form(
            &logged_session(),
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
                ("agree_type", "5"),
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
                ("agree_type", "2"),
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
    fn 游客没有tbs字段() {
        let form = build_agree_form(
            &Session::default(),
            AgreeTarget::Floor {
                thread_id: 1,
                post_id: 2,
            },
            AgreeAction::Like,
        )
        .expect("form");
        assert!(form.iter().all(|(k, _)| k != "tbs"));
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
                    build_agree_form(&session, target, AgreeAction::Like),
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
