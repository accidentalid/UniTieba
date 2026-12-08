//! 互动类接口：点赞 / 踩、收藏帖子、关注吧、关注用户、签到（含一键签到）、拉黑、举报。
//!
//! 都是写操作，需要登录态；接口层不预拦游客，游客调用由服务端返回未登录错误。
//!
//! 通道约定（每个接口只经一个发送点，见 [`send_web_signed`] / [`send_app_signed`]）：
//! - `send_web_signed`：`tiebac.baidu.com` + PC 盐签名 + Cookie 凭据（只带 BDUSS），
//!   对照 aiotieba `core/http.py::pack_web_sign_form_request`（关注 / 取关吧与用户、单吧签到）；
//! - `send_app_signed`：`tiebac.baidu.com` + APP 盐签名表单，凭据随表单自带
//!   （`Session::cred_form`，有 STOKEN 也带），对照 TiebaDesktop `request_mgr.calc_sign`
//!   与 Oolong `signedFormBody`（收藏、一键签到、签到配额、签到状态列表、拉黑查询、举报）；
//! - 点赞单独走 [`ApiClient::app_form_mobile`]：同 `send_app_signed` 的表单，但换成 TiebaDesktop
//!   的移动端请求头 + Cookie，并带设备标识 `cuid`（不带的话服务端一律回 `3280004`，见 [`agree`]）；
//! - 拉黑（设置）走 protobuf 通道，对照 aiotieba `api/set_blacklist`。
//!
//! 来源声明：aiotieba（The Unlicense）、Oolong（GPL-3.0）、TiebaDesktop（MIT）。

pub mod agree;
pub mod blacklist;
pub mod follow;
pub mod report;
pub mod sign;
pub mod store;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

// ---------------------------------------------------------------------------
// DTO
// ---------------------------------------------------------------------------

/// 写操作通用结果：参考库（aiotieba `BoolResponse`、Oolong 的 `JsonObject` 响应）
/// 均不解析这类接口响应体里的业务字段，成功与否由错误码判定。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct WriteResult {}

/// 点赞 / 踩的目标内容。
///
/// `obj_type` 取值对照 TiebaDesktop `OpAgreeObjectType`：1 楼层 / 2 楼中楼 / 3 主题帖；
/// 主题帖的 `post_id` 按参考库要求传首楼 pid。
/// 线上形态是外部标签：`{ "thread": { "threadId": …, "firstFloorPid": … } }` 等。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AgreeTarget {
    /// 主题帖（`obj_type=3`，`post_id` 用首楼 pid）。
    #[serde(rename_all = "camelCase")]
    Thread {
        /// 主题帖 id。
        thread_id: i64,
        /// 首楼 pid。
        first_floor_pid: i64,
    },
    /// 主题下的楼层回复（`obj_type=1`）。
    #[serde(rename_all = "camelCase")]
    Floor {
        /// 主题帖 id。
        thread_id: i64,
        /// 楼层 pid。
        post_id: i64,
    },
    /// 楼中楼回复（`obj_type=2`）。
    #[serde(rename_all = "camelCase")]
    Comment {
        /// 主题帖 id。
        thread_id: i64,
        /// 楼中楼 pid。
        post_id: i64,
    },
}

/// 点赞动作。语义对照 aiotieba `agree` 与 Oolong `opAgree`：`agree_type` 2 赞 / 5 踩，
/// `op_type` "0" 执行 / "1" 撤销，撤销沿用被撤销那个动作的类型（见 `agree.rs` 模块注释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AgreeAction {
    /// 赞。
    Like,
    /// 踩。
    Dislike,
    /// 撤销已点的赞。
    Undo,
    /// 撤销已点的踩。
    UndoDislike,
}

/// 点赞响应中有用字段（对照 Oolong `AgreeService.kt::AgreeResponse`，不猜其他字段）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgreeResult {
    /// 操作后该内容的累计赞成数（服务端以字符串下发，这里转成数字）。
    pub score: i64,
    /// 是否本次是该用户对此内容第一次点赞（`is_first_agree == "1"`）。
    pub is_first_agree: bool,
}

/// 收藏列表里的作者信息（对照 Oolong `ThreadStoreResponse.Author`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StoredThreadAuthor {
    /// 楼主 uid。
    pub uid: i64,
    /// 用户名。
    pub name: String,
    /// 展示名（吧友昵称，可为空）。
    pub name_show: String,
    /// portrait 标识（拼接头像 URL 用）。
    pub portrait: String,
}

/// 收藏列表里的单个帖子卡片（对照 Oolong `ThreadStoreResponse.StoredThread`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StoredThread {
    /// 主题帖 id。
    pub thread_id: i64,
    /// 标题。
    pub title: String,
    /// 所属吧名。
    pub forum_name: String,
    /// 楼主信息。
    pub author: StoredThreadAuthor,
    /// 原帖是否已被删除（"1" 为已删）。
    pub is_deleted: bool,
    /// 最新回复的 pid。
    pub max_pid: i64,
    /// 上次读到位置对应的 pid（未读起点）。
    pub mark_pid: i64,
    /// 最新回复所在楼层号。
    pub post_no: i64,
    /// mark 之后的新回复数。
    pub new_post_count: i64,
}

/// 收藏列表一页（offset / rn 分页，下一页 offset = 当前 offset + rn）。
///
/// 响应没有 `has_more`（Oolong 也没有）：本页条数少于 `page_size` 即是最后一页。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StoredThreadsPage {
    /// 本页收藏的帖子。
    pub items: Vec<StoredThread>,
}

/// 单吧内的等级信息（对照 Oolong `SignResponse.LevelInfo`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumLevelInfo {
    /// 等级 id。
    pub id: i64,
    /// 等级名称（头衔）。
    pub name: String,
    /// 该等级所需经验。
    pub score: i64,
}

/// 单吧签到结果（对照 Oolong `SignService.kt::SignResponse.user_info`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SignForumResult {
    /// 用户 id。
    pub user_id: i64,
    /// 今天是否已签到（签到成功后服务端回 "1"）。
    pub is_sign_in: bool,
    /// 连续签到天数。
    pub cont_sign_num: i64,
    /// 本吧签到排名。
    pub user_sign_rank: i64,
    /// 签到时间（Unix 秒）。
    pub sign_time: i64,
    /// 本次签到获得的经验值（0 表示没有获得，如重复签到）。
    pub sign_bonus_point: i64,
    /// 当前头衔名称。
    pub level_name: String,
    /// 升到下一级所需经验。
    pub levelup_score: i64,
    /// 吧内各等级的经验对照表。
    pub level_list: Vec<ForumLevelInfo>,
}

/// 一键签到里单个吧的结果（对照 Oolong `MSignResponse.ForumResult`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MSignForumResult {
    /// 吧 id。
    pub forum_id: i64,
    /// 吧名。
    pub forum_name: String,
    /// 本次是否签到成功。
    pub signed: bool,
    /// 连续签到天数。
    pub sign_day_count: i64,
    /// 签到后当前经验。
    pub cur_score: i64,
    /// 该吧签到失败的服务端错误码（成功时为空）。
    pub error_no: Option<i64>,
    /// 该吧签到失败的用户可读信息（usermsg / errmsg 取第一个非空者）。
    pub error_message: Option<String>,
}

/// 一键签到整体结果（对照 Oolong `MSignResponse`）。
///
/// 整体被拒（超时、资格不足等）时不作为错误抛出，而是把服务端给的用户可读
/// 文案放进 [`MSignResult::refusal`]（Oolong 的处理方式，便于前端直接展示）。
/// 注意：只有服务端用 `error_code == 0` 表达拒绝时才会走到这里；非 0 的 `error_code`
/// 会先被通道抛成业务错误。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MSignResult {
    /// 服务端是否要求弹确认框（"1" 为是）。
    pub show_dialog: bool,
    /// 签到公告文案。
    pub sign_notice: Option<String>,
    /// 错过签到时段的提示文案。
    pub timeout_notice: Option<String>,
    /// 每个吧的签到结果。
    pub results: Vec<MSignForumResult>,
    /// 一个吧都没签成时服务端给出的原因（error.usermsg / sign_notice / error.errmsg
    /// 取第一个非空者）；只要有吧签成就为空。
    pub refusal: Option<String>,
}

/// 一键签到的用户配额（对照 Oolong `SignService.kt::ForumListResponse`，
/// 接口 `c/f/forum/getforumlist` 只返回这两个覆盖范围字段）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MSignQuota {
    /// 一键签到覆盖的最低吧内等级。
    pub level: i64,
    /// 一键签到最多覆盖多少个吧。
    pub max_forums: i64,
}

/// 关注列表里单个吧今天的签到状态（对照 Oolong `ForumGuideResponse.LikeForum`，
/// 接口 `c/f/forum/forumGuide`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SignStatusForum {
    /// 吧 id。
    pub forum_id: i64,
    /// 吧名。
    pub forum_name: String,
    /// 用户在该吧的等级。
    pub level_id: i64,
    /// 今天是否已签到。
    pub signed_today: bool,
    /// 吧头像地址。
    pub avatar: String,
}

/// 今天各吧签到状态列表的一页（`page_no` / `res_num` 分页）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SignStatusPage {
    /// 本页的关注吧及签到状态。
    pub forums: Vec<SignStatusForum>,
    /// 是否还有下一页。
    pub has_more: bool,
}

/// 拉黑范围：对被拉黑用户分别禁止关注 / 互动 / 私信
/// （对照 aiotieba `enums.BlacklistType` 的 FOLLOW / INTERACT / CHAT 三个位）。
/// 全部为 `false` 即取消拉黑。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BlacklistPermissions {
    /// 禁止对方关注我。
    pub follow: bool,
    /// 禁止对方与我互动（回复 / 点赞等）。
    pub interact: bool,
    /// 禁止对方给我发私信。
    pub chat: bool,
}

/// 举报入口信息（对照 Oolong `ThreadService.kt::CheckReportResponse`：
/// 服务端为这次举报准备的网页地址）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReportInfo {
    /// 举报页地址（需在应用内 / 外部浏览器打开）。
    pub url: String,
}

// ---------------------------------------------------------------------------
// 发送点与共用助手
// ---------------------------------------------------------------------------

/// 互动写接口发送点之一（aiotieba `pack_web_sign_form_request` 的对应通道）：
/// `tiebac.baidu.com` + PC 盐签名 + Cookie 凭据。走这条通道的接口只经此一处发送。
pub(crate) async fn send_web_signed(
    client: &ApiClient,
    session: &Session,
    path: &str,
    form: &[(String, String)],
    referer: Option<&str>,
) -> Result<Value, TiebaError> {
    client
        .app_web_form(path, form, session.creds.as_ref(), referer)
        .await
}

/// 互动写接口发送点之二（TiebaDesktop `calc_sign` / Oolong `signedFormBody` 的对应通道）：
/// `tiebac.baidu.com` + APP 盐签名表单，凭据由调用方经 `Session::cred_form` 放进表单。
/// 走这条通道的接口只经此一处发送。
pub(crate) async fn send_app_signed(
    client: &ApiClient,
    path: &str,
    form: &[(String, String)],
) -> Result<Value, TiebaError> {
    client.app_form(path, form).await
}

/// 检查响应里嵌套的 `error: {errno, errmsg}` 错误对象。
///
/// 部分 `/c` 接口（关注吧、收藏列表、一键签到）除 `error_code` 外还用这个形态报错
/// （对照 aiotieba `follow_forum` / `sign_forums` 与 Oolong `ThreadStoreResponse.Error`）。
pub(crate) fn check_nested_error(value: &Value) -> Result<(), TiebaError> {
    let Some(error) = value.get("error") else {
        return Ok(());
    };
    let Some(raw) = error.get("errno") else {
        return Ok(());
    };
    if raw.is_null() {
        return Ok(());
    }
    let code = raw
        .as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("error.errno 无法识别: {raw}")))?;
    if code != 0 {
        let message = error
            .get("errmsg")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        return Err(TiebaError::Api { code, message });
    }
    Ok(())
}

/// 检查响应顶层的 `errno` / `errmsg` 错误形态（对照 Oolong `CheckReportResponse`）。
pub(crate) fn check_top_errno(value: &Value) -> Result<(), TiebaError> {
    let Some(raw) = value.get("errno") else {
        return Ok(());
    };
    if raw.is_null() {
        return Ok(());
    }
    let code = raw
        .as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("errno 无法识别: {raw}")))?;
    if code != 0 {
        let message = value
            .get("errmsg")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        return Err(TiebaError::Api { code, message });
    }
    Ok(())
}

/// 必需的数字（或数字字符串）字段，缺失 / 无法识别时返回响应异常。
pub(crate) fn need_num(item: &Value, what: &str) -> Result<i64, TiebaError> {
    let Some(raw) = item.get(what) else {
        return Err(TiebaError::Decode(format!("响应条目缺少 {what}")));
    };
    raw.as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("响应条目 {what} 无法识别: {raw}")))
}

/// 可选的数字（或数字字符串）字段，缺失 / 无法识别时为 `None`。
pub(crate) fn opt_num(item: &Value, what: &str) -> Option<i64> {
    item.get(what)?.as_i64().or_else(|| {
        item.get(what)?
            .as_str()
            .and_then(|s| s.trim().parse::<i64>().ok())
    })
}

/// 可选的字符串字段。
pub(crate) fn opt_str<'a>(item: &'a Value, what: &str) -> Option<&'a str> {
    item.get(what).and_then(Value::as_str)
}

/// 真值判断（对照参考库的 `bool(int(...))` 与 `"1"` / `"true"` 用法）：
/// 数字非 0、字符串数字非 0、字符串 "true"、布尔 true 都为真。
pub(crate) fn truthy(raw: Option<&Value>) -> bool {
    let Some(raw) = raw else {
        return false;
    };
    raw.as_bool().unwrap_or_else(|| {
        raw.as_i64().map(|n| n != 0).unwrap_or_else(|| {
            raw.as_str()
                .is_some_and(|s| s == "true" || s.trim().parse::<i64>().is_ok_and(|n| n != 0))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 嵌套error错误形态() {
        let err = check_nested_error(&json!({"error": {"errno": "5", "errmsg": "尚未登录"}}))
            .unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 5, .. }));
        assert!(err.to_string().contains("尚未登录"));
        // 数字形态
        let err = check_nested_error(&json!({"error": {"errno": 7, "errmsg": "x"}})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 7, .. }));
        // 成功形态
        assert!(check_nested_error(&json!({"error": {"errno": "0"}})).is_ok());
        assert!(check_nested_error(&json!({"error": {}})).is_ok());
        assert!(check_nested_error(&json!({"no_error": 1})).is_ok());
        // 无法识别
        assert!(matches!(
            check_nested_error(&json!({"error": {"errno": "abc"}})),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 顶层errno错误形态() {
        let err = check_top_errno(&json!({"errno": 2, "errmsg": "参数错误"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 2, .. }));
        assert!(check_top_errno(&json!({"errno": 0, "errmsg": ""})).is_ok());
        assert!(check_top_errno(&json!({"data": {"url": "https://x"}})).is_ok());
        assert!(matches!(check_top_errno(&json!({"errno": null})), Ok(())));
    }

    #[test]
    fn 数字与字符串辅助() {
        let item = json!({"a": "12", "b": 34, "c": "x"});
        assert_eq!(need_num(&item, "a").unwrap(), 12);
        assert_eq!(need_num(&item, "b").unwrap(), 34);
        assert!(matches!(need_num(&item, "z"), Err(TiebaError::Decode(_))));
        assert!(matches!(need_num(&item, "c"), Err(TiebaError::Decode(_))));
        assert_eq!(opt_num(&item, "a"), Some(12));
        assert_eq!(opt_num(&item, "z"), None);
        assert_eq!(opt_num(&item, "c"), None);
        assert_eq!(opt_str(&item, "c"), Some("x"));
        assert_eq!(opt_str(&item, "z"), None);
    }

    #[test]
    fn truthy判断() {
        assert!(truthy(Some(&json!(1))));
        assert!(truthy(Some(&json!("1"))));
        assert!(truthy(Some(&json!(true))));
        assert!(truthy(Some(&json!("true"))));
        assert!(!truthy(Some(&json!(0))));
        assert!(!truthy(Some(&json!("0"))));
        assert!(!truthy(Some(&json!(false))));
        assert!(!truthy(Some(&json!("false"))));
        assert!(!truthy(None));
    }

    /// DTO 的 serde 输出保持 camelCase（前端绑定依赖这一点）。
    #[test]
    fn dto序列化为camel_case() {
        let item = StoredThread {
            thread_id: 1,
            forum_name: "吧".to_owned(),
            ..StoredThread::default()
        };
        let text = serde_json::to_string(&item).expect("serialize");
        assert!(text.contains("\"threadId\""));
        assert!(text.contains("\"forumName\""));
        assert!(text.contains("\"isDeleted\""));
    }

    /// 入参枚举的线上形态：外部标签 + 变体内字段 camelCase（前端绑定依赖这一点）。
    #[test]
    fn 入参枚举serde形态() {
        let target = AgreeTarget::Thread {
            thread_id: 1,
            first_floor_pid: 2,
        };
        assert_eq!(
            serde_json::to_string(&target).expect("serialize"),
            r#"{"thread":{"threadId":1,"firstFloorPid":2}}"#
        );
        let parsed: AgreeTarget =
            serde_json::from_str(r#"{"floor":{"threadId":3,"postId":4}}"#).expect("deserialize");
        assert_eq!(
            parsed,
            AgreeTarget::Floor {
                thread_id: 3,
                post_id: 4
            }
        );
        assert_eq!(
            serde_json::to_string(&AgreeAction::UndoDislike).expect("serialize"),
            r#""undoDislike""#
        );
        let action: AgreeAction = serde_json::from_str(r#""like""#).expect("deserialize");
        assert_eq!(action, AgreeAction::Like);
    }
}
