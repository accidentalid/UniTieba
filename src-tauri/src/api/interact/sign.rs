//! 吧签到：单吧签到 / 一键签到 / 今天各吧签到状态列表（App 主机，网页签名与 App 表单通道）。
//!
//! - 单吧签到 `/c/c/forum/sign`：aiotieba `api/sign_forum/_api.py` 走网页签名表单，
//!   表单只有 `kw` + `_client_version`；Oolong `SignRemoteDataSource::sign` 另带
//!   `fid` 与 `tbs`（真实客户端都带），这里取 Oolong 的字段集（kw + fid + tbs）。
//!   响应解析照 Oolong `SignService.kt::SignResponse.user_info`（aiotieba 还在
//!   `sign_bonus_point == 0` 时报错——比如当天已签过——这里改为把字段原样给出、
//!   由上层决定提示，见模块末尾测试）。
//! - 一键签到 `/c/c/forum/msign`：Oolong `mSign` 走 App 盐签名表单（字段
//!   `user_id` + `forum_ids`（逗号分隔，至多 50 个）+ `authsid="null"` + `tbs`）；
//!   aiotieba `api/sign_forums/_api.py` 的版本发到 web 主机且不签名，与本项目
//!   通道不符，故取 Oolong 版。响应解析照 Oolong `MSignResponse`：
//!   `info` 整体被拒时可能不是数组（按空列表处理）；一个吧都没签成时不抛错，
//!   拒绝原因从 `error.usermsg` / `sign_notice` / `error.errmsg` 取第一个非空者
//!   放进 `refusal`（有吧签成时 `refusal` 为空）。
//! - 一键签到配额 `/c/f/forum/getforumlist`：Oolong `forumList`，只返回
//!   `level` / `msign_step_num` 两个覆盖范围字段。
//! - 今天各吧签到状态 `/c/f/forum/forumGuide`：Oolong `LikeRemoteDataSource::forumGuide`
//!   （`OKSigner` 用它拿关注列表的 `is_sign`），字段 `page_no` / `res_num` /
//!   `sort_type=3` / `call_from=3` / `top_forum_num=0` + `tbs`。

use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{
    ForumLevelInfo, MSignForumResult, MSignQuota, MSignResult, SignForumResult, SignStatusForum,
    SignStatusPage, need_num, opt_num, opt_str, send_app_signed, send_web_signed, truthy,
};

const SIGN_PATH: &str = "/c/c/forum/sign";
const MSIGN_PATH: &str = "/c/c/forum/msign";
const QUOTA_PATH: &str = "/c/f/forum/getforumlist";
const GUIDE_PATH: &str = "/c/f/forum/forumGuide";

/// 一键签到单次最多个数（Oolong `MAX_MSIGN_FORUMS`）。
pub const MAX_MSIGN_FORUMS: usize = 50;

/// 签到单个吧（需登录态）。`fid` 吧 id、`fname` 吧名。
pub async fn sign_forum(
    client: &ApiClient,
    session: &Session,
    fid: i64,
    fname: &str,
) -> Result<SignForumResult, TiebaError> {
    let form = build_sign_form(fid, fname, session.tbs.as_deref())?;
    let value = send_web_signed(client, session, SIGN_PATH, &form, None).await?;
    parse_sign_result(&value)
}

/// 一键签到（需登录态；`forum_ids` 至多 [`MAX_MSIGN_FORUMS`] 个）。
///
/// **`forum_ids` 并不限制签到范围**（2026-12-08 实测）：只传一个吧 id，服务端仍把
/// 该账号全部关注的吧（33 个）都签了。调用方必须把它当作「给所有关注的吧签到」，
/// 执行前让用户确认，不能拿它做单吧签到的替身。
pub async fn sign_forums(
    client: &ApiClient,
    session: &Session,
    forum_ids: &[i64],
) -> Result<MSignResult, TiebaError> {
    let form = build_msign_form(session, forum_ids)?;
    let value = send_app_signed(client, MSIGN_PATH, &form).await?;
    parse_msign_result(&value)
}

/// 一键签到的用户配额（覆盖的最低等级与最多吧数；需登录态）。
pub async fn get_msign_quota(
    client: &ApiClient,
    session: &Session,
) -> Result<MSignQuota, TiebaError> {
    let mut form = session.cred_form();
    if let Some(uid) = session.uid_str() {
        form.push(("user_id".to_owned(), uid));
    }
    let value = send_app_signed(client, QUOTA_PATH, &form).await?;
    parse_msign_quota(&value)
}

/// 关注列表一页（含今天是否已签到，需登录态）。`page` 从 1 起，`page_size` 建议与参考库
/// 一致取 50。
pub async fn get_today_sign_list(
    client: &ApiClient,
    session: &Session,
    page: u32,
    page_size: u32,
) -> Result<SignStatusPage, TiebaError> {
    let form = build_guide_form(session, page, page_size)?;
    let value = send_app_signed(client, GUIDE_PATH, &form).await?;
    parse_sign_status(&value)
}

/// 构造单吧签到表单（纯函数）：kw + fid + tbs（`_client_type` / `_client_version` /
/// `sign` 由通道补上，凭据走 Cookie）。
pub(crate) fn build_sign_form(
    fid: i64,
    fname: &str,
    tbs: Option<&str>,
) -> Result<Vec<(String, String)>, TiebaError> {
    if fid <= 0 {
        return Err(TiebaError::InvalidInput(format!("fid 必须为正数: {fid}")));
    }
    if fname.is_empty() {
        return Err(TiebaError::InvalidInput("吧名不能为空".to_owned()));
    }
    let mut form = vec![
        ("kw".to_owned(), fname.to_owned()),
        ("fid".to_owned(), fid.to_string()),
    ];
    if let Some(tbs) = tbs {
        form.push(("tbs".to_owned(), tbs.to_owned()));
    }
    Ok(form)
}

/// 构造一键签到表单（纯函数）：凭据 + user_id + forum_ids + authsid="null" + tbs。
pub(crate) fn build_msign_form(
    session: &Session,
    forum_ids: &[i64],
) -> Result<Vec<(String, String)>, TiebaError> {
    if forum_ids.is_empty() {
        return Err(TiebaError::InvalidInput("forum_ids 不能为空".to_owned()));
    }
    if forum_ids.len() > MAX_MSIGN_FORUMS {
        return Err(TiebaError::InvalidInput(format!(
            "一键签到一次最多 {} 个吧: {}",
            MAX_MSIGN_FORUMS,
            forum_ids.len()
        )));
    }
    if forum_ids.iter().any(|fid| *fid <= 0) {
        return Err(TiebaError::InvalidInput(
            "forum_ids 必须全为正数".to_owned(),
        ));
    }
    let mut form = session.cred_form();
    if let Some(uid) = session.uid_str() {
        form.push(("user_id".to_owned(), uid));
    }
    form.push((
        "forum_ids".to_owned(),
        forum_ids
            .iter()
            .map(|fid| fid.to_string())
            .collect::<Vec<_>>()
            .join(","),
    ));
    // Oolong：authsid 恒以字面 "null" 发送（拿到真实 authsid 前的占位）
    form.push(("authsid".to_owned(), "null".to_owned()));
    form.extend(session.tbs_form());
    Ok(form)
}

/// 构造签到状态列表表单（纯函数），对照 Oolong forumGuide。
pub(crate) fn build_guide_form(
    session: &Session,
    page: u32,
    page_size: u32,
) -> Result<Vec<(String, String)>, TiebaError> {
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    if page_size == 0 || page_size > 100 {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 1..=100 内: {page_size}"
        )));
    }
    let mut form = session.cred_form();
    form.push(("page_no".to_owned(), page.to_string()));
    form.push(("res_num".to_owned(), page_size.to_string()));
    form.push(("sort_type".to_owned(), "3".to_owned()));
    form.push(("call_from".to_owned(), "3".to_owned()));
    form.push(("top_forum_num".to_owned(), "0".to_owned()));
    form.extend(session.tbs_form());
    Ok(form)
}

/// 解析单吧签到响应（纯函数），字段对照 Oolong `SignResponse.UserInfo`。
/// `user_info` 缺失视为响应异常；aiotieba 对 `sign_bonus_point == 0` 报错的分支
/// 在这里改为正常返回（当天已签时 bonus 为 0，交给上层提示）。
pub(crate) fn parse_sign_result(value: &Value) -> Result<SignForumResult, TiebaError> {
    let user_info = value
        .get("user_info")
        .ok_or_else(|| TiebaError::Decode("签到响应缺少 user_info".to_owned()))?;
    let level_list = user_info
        .get("all_level_info")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|item| ForumLevelInfo {
                    id: opt_num(item, "id").unwrap_or(0),
                    name: opt_str(item, "name").unwrap_or_default().to_owned(),
                    score: opt_num(item, "score").unwrap_or(0),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(SignForumResult {
        user_id: opt_num(user_info, "user_id").unwrap_or(0),
        is_sign_in: truthy(user_info.get("is_sign_in")),
        cont_sign_num: opt_num(user_info, "cont_sign_num").unwrap_or(0),
        user_sign_rank: opt_num(user_info, "user_sign_rank").unwrap_or(0),
        sign_time: opt_num(user_info, "sign_time").unwrap_or(0),
        sign_bonus_point: opt_num(user_info, "sign_bonus_point").unwrap_or(0),
        level_name: opt_str(user_info, "level_name")
            .unwrap_or_default()
            .to_owned(),
        levelup_score: opt_num(user_info, "levelup_score").unwrap_or(0),
        level_list,
    })
}

/// 解析一键签到响应（纯函数），对照 Oolong `MSignResponse`。
///
/// 整体被拒不抛错：**一个吧都没签成时**（`info` 不是数组，或没有任何一项 `signed`），
/// 原因进 `refusal`；有吧签成则 `refusal` 为空，`sign_notice` 照常给出
/// （Oolong `refusal` 的注释：What to tell the user when no forum was signed in to）。
/// 服务端若用非 0 `error_code` 表达拒绝，会先被通道抛成业务错误，走不到这里
/// （文案在错误的 `message` 里，不会丢）。
pub(crate) fn parse_msign_result(value: &Value) -> Result<MSignResult, TiebaError> {
    let error = value.get("error");

    // `info` 被整体拒绝时是字符串（Oolong 用序列化器把它折成空列表）
    let results: Vec<MSignForumResult> = value
        .get("info")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|item| MSignForumResult {
                    forum_id: opt_num(item, "forum_id").unwrap_or(0),
                    forum_name: opt_str(item, "forum_name").unwrap_or_default().to_owned(),
                    signed: truthy(item.get("signed")),
                    sign_day_count: opt_num(item, "sign_day_count").unwrap_or(0),
                    cur_score: opt_num(item, "cur_score").unwrap_or(0),
                    error_no: item.get("error").and_then(|error| opt_num(error, "err_no")),
                    error_message: [
                        item.get("error")
                            .and_then(|error| opt_str(error, "usermsg")),
                        item.get("error").and_then(|error| opt_str(error, "errmsg")),
                    ]
                    .into_iter()
                    .flatten()
                    .find(|text| !text.trim().is_empty())
                    .map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default();

    // Oolong 的取值链：error.usermsg → sign_notice → error.errmsg，取第一个非空者
    let refusal = (!results.iter().any(|item| item.signed))
        .then(|| {
            [
                error.and_then(|error| opt_str(error, "usermsg")),
                opt_str(value, "sign_notice"),
                error.and_then(|error| opt_str(error, "errmsg")),
            ]
            .into_iter()
            .flatten()
            .find(|text| !text.trim().is_empty())
            .map(str::to_owned)
        })
        .flatten();

    Ok(MSignResult {
        show_dialog: truthy(value.get("show_dialog")),
        sign_notice: opt_str(value, "sign_notice").map(str::to_owned),
        timeout_notice: opt_str(value, "timeout_notice").map(str::to_owned),
        results,
        refusal,
    })
}

/// 解析一键签到配额响应（纯函数），字段对照 Oolong `ForumListResponse`。
pub(crate) fn parse_msign_quota(value: &Value) -> Result<MSignQuota, TiebaError> {
    Ok(MSignQuota {
        level: opt_num(value, "level").unwrap_or(0),
        max_forums: opt_num(value, "msign_step_num").unwrap_or(0),
    })
}

/// 解析签到状态列表响应（纯函数），字段对照 Oolong `ForumGuideResponse`。
pub(crate) fn parse_sign_status(value: &Value) -> Result<SignStatusPage, TiebaError> {
    let mut forums = Vec::new();
    if let Some(list) = value.get("like_forum").and_then(Value::as_array) {
        for item in list {
            forums.push(SignStatusForum {
                forum_id: need_num(item, "forum_id")?,
                forum_name: opt_str(item, "forum_name").unwrap_or_default().to_owned(),
                level_id: opt_num(item, "level_id").unwrap_or(0),
                signed_today: truthy(item.get("is_sign")),
                avatar: opt_str(item, "avatar").unwrap_or_default().to_owned(),
            });
        }
    }
    // Oolong：has_more 以字符串 "true" / "1" 下发
    let has_more = matches!(
        opt_str(value, "like_forum_has_more"),
        Some("true") | Some("1")
    );
    Ok(SignStatusPage { forums, has_more })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                name: "tester".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        }
    }

    fn pairs(form: &[(String, String)]) -> Vec<(&str, &str)> {
        form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }

    #[test]
    fn 单吧签到表单字段() {
        let form = build_sign_form(3056531, "csgo", Some("FAKE_TBS_FOR_TEST")).expect("form");
        assert_eq!(
            pairs(&form),
            vec![
                ("kw", "csgo"),
                ("fid", "3056531"),
                ("tbs", "FAKE_TBS_FOR_TEST"),
            ]
        );
        // 游客没有 tbs
        let form = build_sign_form(1, "x", None).expect("form");
        assert!(form.iter().all(|(k, _)| k != "tbs"));
        // 参数校验
        assert!(matches!(
            build_sign_form(0, "x", None),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_sign_form(1, "", None),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 一键签到表单字段() {
        let form = build_msign_form(&logged_session(), &[1, 2, 3]).expect("form");
        let form = pairs(&form);
        assert!(form.contains(&("BDUSS", "FAKE_BDUSS_FOR_TEST")));
        assert!(form.contains(&("user_id", "42")));
        assert!(form.contains(&("forum_ids", "1,2,3")));
        assert!(form.contains(&("authsid", "null")));
        assert!(form.contains(&("tbs", "FAKE_TBS_FOR_TEST")));
    }

    #[test]
    fn 一键签到参数校验() {
        let session = logged_session();
        assert!(matches!(
            build_msign_form(&session, &[]),
            Err(TiebaError::InvalidInput(_))
        ));
        let too_many: Vec<i64> = (1..=MAX_MSIGN_FORUMS as i64 + 1).collect();
        assert!(matches!(
            build_msign_form(&session, &too_many),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_msign_form(&session, &[1, 0]),
            Err(TiebaError::InvalidInput(_))
        ));
        // 恰好 50 个合法
        let ok: Vec<i64> = (1..=MAX_MSIGN_FORUMS as i64).collect();
        assert!(build_msign_form(&session, &ok).is_ok());
    }

    #[test]
    fn 签到状态列表表单字段() {
        let form = build_guide_form(&logged_session(), 2, 50).expect("form");
        let form = pairs(&form);
        assert!(form.contains(&("page_no", "2")));
        assert!(form.contains(&("res_num", "50")));
        assert!(form.contains(&("sort_type", "3")));
        assert!(form.contains(&("call_from", "3")));
        assert!(form.contains(&("top_forum_num", "0")));
        assert!(form.contains(&("tbs", "FAKE_TBS_FOR_TEST")));
        assert!(matches!(
            build_guide_form(&logged_session(), 0, 50),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 解析单吧签到结果() {
        let value = json!({
            "error_code": 0,
            "user_info": {
                "user_id": "42",
                "is_sign_in": "1",
                "cont_sign_num": "6",
                "user_sign_rank": "101",
                "sign_time": "1730000000",
                "sign_bonus_point": "8",
                "level_name": "中级粉丝",
                "levelup_score": "1200",
                "all_level_info": [
                    {"id": "1", "name": "初级粉丝", "score": "0"},
                    {"id": "2", "name": "中级粉丝", "score": "1000"}
                ]
            }
        });
        let result = parse_sign_result(&value).unwrap();
        assert_eq!(result.user_id, 42);
        assert!(result.is_sign_in);
        assert_eq!(result.cont_sign_num, 6);
        assert_eq!(result.sign_bonus_point, 8);
        assert_eq!(result.level_name, "中级粉丝");
        assert_eq!(result.level_list.len(), 2);
        assert_eq!(result.level_list[1].name, "中级粉丝");
    }

    #[test]
    fn 单吧签到缺user_info是响应异常() {
        assert!(matches!(
            parse_sign_result(&json!({"error_code": 0})),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 当天已签时bonus为0仍正常返回() {
        // 对照 aiotieba 报 TiebaValueError 的分支：这里不抛错
        let value = json!({"user_info": {"is_sign_in": "1", "sign_bonus_point": "0"}});
        let result = parse_sign_result(&value).unwrap();
        assert_eq!(result.sign_bonus_point, 0);
        assert!(result.is_sign_in);
    }

    #[test]
    fn 解析一键签到结果() {
        let value = json!({
            "error_code": 0,
            "show_dialog": "0",
            "sign_notice": "签到活动进行中",
            "info": [
                {
                    "forum_id": "1",
                    "forum_name": "吧一",
                    "signed": "1",
                    "sign_day_count": "5",
                    "cur_score": "300"
                },
                {
                    "forum_id": "2",
                    "forum_name": "吧二",
                    "signed": "0",
                    "error": {"err_no": "1", "errmsg": "吧已被封禁", "usermsg": ""}
                }
            ]
        });
        let result = parse_msign_result(&value).unwrap();
        assert!(!result.show_dialog);
        assert_eq!(result.sign_notice.as_deref(), Some("签到活动进行中"));
        assert_eq!(result.results.len(), 2);
        assert!(result.results[0].signed);
        assert_eq!(result.results[0].sign_day_count, 5);
        assert_eq!(result.results[1].error_no, Some(1));
        assert_eq!(
            result.results[1].error_message.as_deref(),
            Some("吧已被封禁")
        );
        // 有吧签成：即使带 sign_notice 也不算被拒，前端据此提示成功
        assert_eq!(result.refusal, None);
    }

    #[test]
    fn 一键签到整体被拒() {
        // `info` 不是数组 + error 带拒绝原因：折成空列表，原因进 refusal
        let value = json!({
            "error_code": 0,
            "info": "只有字符串",
            "error": {"errno": 2, "errmsg": "签到失败", "usermsg": "今天已经签到过了"}
        });
        let result = parse_msign_result(&value).unwrap();
        assert!(result.results.is_empty());
        assert_eq!(
            result.refusal.as_deref(),
            Some("今天已经签到过了"),
            "usermsg 优先于 errmsg"
        );
        // 每个吧都没签成：error 缺失时 refusal 由 sign_notice 兜底（Oolong 的取值链）
        let value = json!({
            "info": [{"forum_id": "2", "signed": "0"}],
            "sign_notice": "签到活动进行中"
        });
        let result = parse_msign_result(&value).unwrap();
        assert_eq!(result.results.len(), 1);
        assert_eq!(result.refusal.as_deref(), Some("签到活动进行中"));
    }

    #[test]
    fn 解析一键签到配额() {
        let value = json!({"level": "4", "msign_step_num": "20"});
        let quota = parse_msign_quota(&value).unwrap();
        assert_eq!(quota.level, 4);
        assert_eq!(quota.max_forums, 20);
        let empty = parse_msign_quota(&json!({})).unwrap();
        assert_eq!(empty.level, 0);
    }

    #[test]
    fn 解析签到状态列表() {
        let value = json!({
            "like_forum": [
                {"forum_id": "3056531", "forum_name": "csgo", "level_id": "7", "is_sign": "1",
                 "avatar": "https://img/x.png"},
                {"forum_id": 8, "forum_name": "吧名", "is_sign": "0"}
            ],
            "like_forum_has_more": "true"
        });
        let page = parse_sign_status(&value).unwrap();
        assert!(page.has_more);
        assert_eq!(page.forums.len(), 2);
        assert_eq!(page.forums[0].forum_id, 3056531);
        assert!(page.forums[0].signed_today);
        assert!(!page.forums[1].signed_today);
        // 缺 forum_id 是响应异常
        let bad = parse_sign_status(&json!({"like_forum": [{"forum_name": "x"}]}));
        assert!(matches!(bad, Err(TiebaError::Decode(_))));
        // has_more 其余形态
        let page = parse_sign_status(&json!({"like_forum_has_more": "false"})).unwrap();
        assert!(!page.has_more);
        let page = parse_sign_status(&json!({})).unwrap();
        assert!(!page.has_more);
    }
}
