//! 用户关注的吧列表：hybrid 通道 `/c/f/forum/like`（需登录）。
//!
//! 对照 aiotieba `api/get_follow_forums`（The Unlicense）：PC 盐签名表单 POST，
//! 表单字段 `friend_uid` / `page_no` / `page_size`；响应 JSON 里
//! `forum_list.non-gconforum` + `gconforum` 为关注列表，`has_more` 标记分页。
//! 发送侧由 [`crate::http`] 统一补 `_client_type` 与 PC 盐 `sign` 并检查错误码。
//!
//! 需登录态：游客请求会得到服务端业务错误码（属正常行为）。

use serde::Serialize;
use serde_json::Value;

use crate::error::TiebaError;
use crate::http::{ApiClient, HybridMethod};
use crate::session::Session;

/// 接口路径。
const PATH: &str = "/c/f/forum/like";

/// `page_size` 允许的范围（client.py：`check_rn(rn, 1, 200)`）。
const PAGE_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=200;

/// 单个关注的吧。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FollowedForum {
    /// 吧 id（fid）。
    pub fid: i64,
    /// 吧名。
    pub fname: String,
    /// 用户在该吧的等级。
    pub level: i32,
    /// 用户在该吧的经验值。
    pub exp: i64,
}

/// 关注吧列表页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FollowedForumsPage {
    /// 是否还有下一页。
    pub has_more: bool,
    /// 本页关注的吧。
    pub forums: Vec<FollowedForum>,
}

/// 拉取指定用户关注的吧列表（需登录；游客返回业务错误）。
///
/// `uid` 为目标用户 id（通常查自己，即登录态的 uid）；`page` 从 1 起；
/// `page_size` 取值 1..=200（建议 50）。
pub async fn get_follow_forums(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
    page_size: u32,
) -> Result<FollowedForumsPage, TiebaError> {
    if uid <= 0 {
        return Err(TiebaError::InvalidInput(format!("uid 必须为正数: {uid}")));
    }
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    if !PAGE_SIZE_RANGE.contains(&page_size) {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 {PAGE_SIZE_RANGE:?} 内: {page_size}"
        )));
    }
    let params = [
        ("friend_uid".to_owned(), uid.to_string()),
        ("page_no".to_owned(), page.to_string()),
        ("page_size".to_owned(), page_size.to_string()),
    ];
    // aiotieba 原样在请求里带 Cookie（BDUSS）；游客传 None
    let value = client
        .hybrid(
            PATH,
            &params,
            HybridMethod::Post,
            session.creds.as_ref(),
            None,
        )
        .await?;
    parse_follow_forums(&value)
}

/// 解析响应 JSON（纯函数）。`forum_list` 缺失（如无关注）时为空页。
fn parse_follow_forums(value: &Value) -> Result<FollowedForumsPage, TiebaError> {
    let has_more = value.get("has_more").map(json_truthy).unwrap_or(false);
    let mut forums = Vec::new();
    if let Some(forum_list) = value.get("forum_list") {
        // 关注列表分两段：普通吧（non-gconforum）与官方吧（gconforum），顺序拼接
        for key in ["non-gconforum", "gconforum"] {
            let Some(list) = forum_list.get(key) else {
                continue;
            };
            let Some(list) = list.as_array() else {
                continue;
            };
            for item in list {
                forums.push(parse_followed_forum(item)?);
            }
        }
    }
    Ok(FollowedForumsPage { has_more, forums })
}

/// 解析单个关注吧条目（纯函数）。
///
/// 字段对照 aiotieba `FollowForum.from_json`：`id` / `name` / `level_id` / `cur_score`，
/// 服务端可能把数字以字符串下发，这里宽松解析。
fn parse_followed_forum(item: &Value) -> Result<FollowedForum, TiebaError> {
    let fid = json_num(item.get("id"), "id")?;
    let fname = item
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let level = json_num(item.get("level_id"), "level_id")? as i32;
    let exp = json_num(item.get("cur_score"), "cur_score")?;
    Ok(FollowedForum {
        fid,
        fname,
        level,
        exp,
    })
}

/// JSON 数字或数字字符串转 i64（纯函数）。
fn json_num(raw: Option<&Value>, what: &str) -> Result<i64, TiebaError> {
    let Some(raw) = raw else {
        return Err(TiebaError::Decode(format!("关注吧条目缺少 {what}")));
    };
    raw.as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("关注吧条目 {what} 无法识别: {raw}")))
}

/// JSON 值的真值判断：aiotieba 用 `bool(int(...))`，数字非 0 / 字符串数字非 0 为真。
fn json_truthy(raw: &Value) -> bool {
    raw.as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .map(|n| n != 0)
        .unwrap_or_else(|| raw.as_bool().unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 参数越界被拒绝() {
        assert!(PAGE_SIZE_RANGE.contains(&1));
        assert!(PAGE_SIZE_RANGE.contains(&200));
        assert!(!PAGE_SIZE_RANGE.contains(&0));
        assert!(!PAGE_SIZE_RANGE.contains(&201));
    }

    #[test]
    fn 解析关注吧列表() {
        let value = json!({
            "error_code": 0,
            "forum_list": {
                "non-gconforum": [
                    {"id": "3056531", "name": "csgo", "level_id": 7, "cur_score": 1200},
                    {"id": 8, "name": "吧名", "level_id": "3", "cur_score": 45}
                ],
                "gconforum": [
                    {"id": 99, "name": "官方吧", "level_id": 1, "cur_score": 0}
                ]
            },
            "has_more": 1
        });
        let page = parse_follow_forums(&value).unwrap();
        assert!(page.has_more);
        assert_eq!(page.forums.len(), 3);
        let first = &page.forums[0];
        assert_eq!(first.fid, 3056531);
        assert_eq!(first.fname, "csgo");
        assert_eq!(first.level, 7);
        assert_eq!(first.exp, 1200);
        // 数字字符串也认
        assert_eq!(page.forums[1].level, 3);
        // gconforum 排在后面
        assert_eq!(page.forums[2].fname, "官方吧");
    }

    #[test]
    fn 无forum_list时空页() {
        let value = json!({"error_code": 0, "has_more": "0"});
        let page = parse_follow_forums(&value).unwrap();
        assert!(!page.has_more);
        assert!(page.forums.is_empty());
    }

    #[test]
    fn 条目缺字段是响应异常() {
        let value = json!({"forum_list": {"non-gconforum": [{"name": "无id"}]}});
        assert!(matches!(
            parse_follow_forums(&value),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn has_more的多种形态() {
        assert!(json_truthy(&json!(1)));
        assert!(json_truthy(&json!("1")));
        assert!(!json_truthy(&json!(0)));
        assert!(!json_truthy(&json!("0")));
        assert!(json_truthy(&json!(true)));
        assert!(!json_truthy(&json!(false)));
    }
}
