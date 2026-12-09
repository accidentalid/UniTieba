//! 用户信息与用户发布内容：protobuf 通道。
//!
//! - `get_user_info`：对照 aiotieba `api/get_uinfo_getuserinfo_app`（cmd=303024，
//!   `/c/u/user/getuserinfo`，The Unlicense）。请求里只带 `user_id`，不带公共参数，
//!   与参考库一致。
//! - `get_user_posts` / `get_user_threads`：对照 aiotieba `api/get_user_contents`
//!   （cmd=303002，`/c/u/feed/userpost`，The Unlicense）。请求与解析照搬其
//!   `client.get_user_posts`（rn∈[1,74]、BDUSS 随会话）与
//!   `client.get_user_threads`（`is_thread=1`、`is_view_card=1`、仅查自己时带 BDUSS）。
//!   版本号两者都用 [`crate::consts::LATEST_VERSION`]：aiotieba 给回复列表配的旧版本号
//!   `"8"` 在 2026-12 实测已失效（该接口带它一律返回空列表，主题帖也一样），
//!   与 Oolong（`UserRemoteDataSource.posts`）和 aiotieba 的 `get_self_user_posts` 的做法一致。
//!
//! 协议结构：`UserPostResIdl.post_list` 的每个条目是一组「所在主题帖 +
//! 该用户在其中的内容」。回复查询（`is_thread=0`）下内容在条目的
//! `content[]`（摘要碎片）；主题帖查询（`is_thread=1`）下条目本身就是主题帖，
//! 正文在 `first_post_content`。解析形态与 aiotieba 的 `UserPostss` /
//! `UserThreads` 一致，这里统一摊平成条目列表；每个条目带所在帖的作者
//! （对照 Oolong `PostInfoList.toUserPost` 的 author），回复条目另带是否楼中楼，
//! 前端据此按帖分组展示（Oolong `UserReplies`）。
//!
//! 分页注意：`UserPostResIdl` 不带任何分页字段（无 has_more / 总页数），
//! 翻页以「某页返回空条目」为准。

use prost::Message;
use serde::Serialize;

use crate::api::{json_i64, json_str};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_user_info` 的命令号。
const CMD_USERINFO: u32 = 303024;
/// `get_user_info` 的接口路径。
const PATH_USERINFO: &str = "/c/u/user/getuserinfo";

/// 用户发布内容的命令号（get_user_posts / get_user_threads 共用）。
const CMD_USER_CONTENTS: u32 = 303002;
/// 用户发布内容的接口路径。
const PATH_USER_CONTENTS: &str = "/c/u/feed/userpost";

/// `get_user_posts` 允许的单页条数范围（client.py：`check_rn(rn, 1, 74)`，
/// 服务端在 rn>=74 后稳定返回 72 条）。
const POSTS_PAGE_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=74;

// ---- DTO（经 tauri-specta 导出为前端 TS 类型）----

/// 用户信息（`getuserinfo` 接口的字段）。
///
/// 该接口只返回以下字段（与 aiotieba `UserInfo_guinfo_app` 一致）；
/// 粉丝数、发帖数、简介等主页统计需要别的接口（profile 等），这里不带。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    /// 用户 id。
    pub id: i64,
    /// 用户名（可能为空）。
    pub name: String,
    /// 昵称（name_show）。
    pub nick_name: String,
    /// 头像 portrait 标识（拼接 `https://himg.bdimg.com/sys/portrait/item/{portrait}.jpg` 使用）。
    pub portrait: String,
    /// 性别：0 未知 / 1 男 / 2 女。
    pub gender: i32,
    /// 是否大会员。
    pub is_vip: bool,
}

/// 用户简要信息（发帖列表条目内携带）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserBrief {
    /// 用户 id。
    pub id: i64,
    /// 用户名。
    pub name: String,
    /// 昵称。
    pub nick_name: String,
    /// 头像 portrait 标识。
    pub portrait: String,
}

/// 用户发布内容条目（主题帖或回复，已摊平）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserContentItem {
    /// 所在吧 id。
    pub forum_id: i64,
    /// 所在吧名。
    pub forum_name: String,
    /// 所在主题帖 id。
    pub thread_id: i64,
    /// 楼层 id（主题帖条目为首楼 id）。
    pub post_id: i64,
    /// 标题：主题帖条目为帖子标题；回复条目为所在主题帖标题（解析时去掉「回复：」前缀）。
    pub title: String,
    /// 文本内容（内容碎片里文本类的拼接）。
    pub text: String,
    /// 缩略图链接（列表卡片用）。
    pub images: Vec<String>,
    /// 高清/原图链接（大图预览与复制用，与 `images` 一一对应）。
    pub origin_images: Vec<String>,
    /// 回复数（回复条目为所在主题帖的回复数）。
    pub reply_num: i32,
    /// 浏览数（回复条目为所在主题帖的浏览数）。
    pub view_num: i32,
    /// 分享数（回复条目无此数据，为 0）。
    pub share_num: i32,
    /// 点赞数（回复条目无此数据，为 0）。
    pub agree: i64,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
    /// 是否主题帖条目（`get_user_threads` 返回的条目为 true）。
    pub is_thread: bool,
    /// 所在主题帖的作者（对照 Oolong `PostInfoList.toUserPost` 的 author）：
    /// 主题帖条目就是发帖人本人，回复条目是被回复帖的楼主。
    pub author: Option<UserBrief>,
    /// 回复条目是否是楼中楼（`post_type == 1`，对照 Oolong `UserReply.isSubPost`）。
    pub is_sub_post: bool,
}

/// 用户发布内容页。协议本身不带分页字段，翻页以「条目是否为空」为准。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserContentPage {
    /// 作者信息（协议无独立字段，从首个条目提取；空页时为 null）。
    pub author: Option<UserBrief>,
    /// 本页条目。
    pub items: Vec<UserContentItem>,
}

// ---- 入口 ----

/// 拉取指定用户的信息（游客可用）。
pub async fn get_user_info(
    client: &ApiClient,
    session: &Session,
    uid: i64,
) -> Result<UserProfile, TiebaError> {
    let _ = session; // 该接口协议上无公共参数字段；保留会话参数以统一签名
    check_uid(uid)?;
    let req = tb::GetUserInfoReqIdl {
        data: Some(tb::get_user_info_req_idl::DataReq { user_id: uid }),
    };
    let res_bytes = client
        .proto(CMD_USERINFO, PATH_USERINFO, req.encode_to_vec())
        .await?;
    let res = tb::GetUserInfoResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("GetUserInfoResIdl: {err}")))?;
    parse_user_info(res)
}

/// 拉取指定用户发布的回复列表（`get_user_posts`）。
///
/// `page` 从 1 起；`page_size` 取值 1..=74（建议 20）。协议无 has_more，
/// 某页返回空即到底。每条带所在吧的 id / 名称。
///
/// 可见范围（2026-12 实测）：只带 BDUSS、不带 STOKEN 的会话只能取到**本人**的回复；
/// 查其他用户时服务端返回错误码 0 的空列表（PC 通道 `/c/u/feed/myThread` 也一样），
/// 与版本号、`q_type` 等字段无关。Oolong 登录时带 `stoken`，能看别人的回复；
/// 本项目的登录流程拿到 STOKEN 后要复测。在那之前，非本人账号不展示「回复」页签。
pub async fn get_user_posts(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
    page_size: u32,
) -> Result<UserContentPage, TiebaError> {
    check_uid(uid)?;
    check_page(page)?;
    if !POSTS_PAGE_SIZE_RANGE.contains(&page_size) {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 {POSTS_PAGE_SIZE_RANGE:?} 内: {page_size}"
        )));
    }
    // 对照 client.get_user_posts；BDUSS 由 common_req 按会话带入
    let req = build_user_contents_req(
        session.common_req(LATEST_VERSION),
        uid,
        page,
        false,
        page_size,
    );
    request_user_contents(client, req, false).await
}

/// 拉取指定用户发布的主题帖列表（`get_user_threads`）。
///
/// `page` 从 1 起；无单页条数参数（服务端固定每页条数）。协议无 has_more，
/// 某页返回空即到底。每条带所在吧的 id / 名称。
pub async fn get_user_threads(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<UserContentPage, TiebaError> {
    check_uid(uid)?;
    check_page(page)?;
    // 对照 client.get_user_threads：is_thread=1 + 最新版本号；仅查自己时带 BDUSS，
    // 这里由 common_req 按会话决定（游客自然不带）
    let req = build_user_contents_req(session.common_req(LATEST_VERSION), uid, page, true, 0);
    request_user_contents(client, req, true).await
}

/// 构造用户发布内容请求消息（纯函数）。
///
/// `is_thread=true` 为主题帖列表（`is_thread=1`、`is_view_card=1`、不带 rn），
/// 否则为回复列表（带 rn）。公共参数由调用方以 `session.common_req(version)` 传入。
fn build_user_contents_req(
    common: tb::CommonReq,
    uid: i64,
    page: u32,
    is_thread: bool,
    page_size: u32,
) -> tb::UserPostReqIdl {
    tb::UserPostReqIdl {
        data: Some(tb::user_post_req_idl::DataReq {
            uid,
            rn: page_size,
            is_thread: u32::from(is_thread),
            need_content: 1,
            pn: page,
            is_view_card: if is_thread { 1 } else { 0 },
            common: Some(common),
        }),
    }
}

/// 发送用户发布内容请求并解析（两个入口共用）。
async fn request_user_contents(
    client: &ApiClient,
    req: tb::UserPostReqIdl,
    is_thread: bool,
) -> Result<UserContentPage, TiebaError> {
    let res_bytes = client
        .proto(CMD_USER_CONTENTS, PATH_USER_CONTENTS, req.encode_to_vec())
        .await?;
    let res = tb::UserPostResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("UserPostResIdl: {err}")))?;
    parse_user_contents(res, is_thread)
}

// ---- 解析（纯函数）----

/// 解析用户信息响应。
fn parse_user_info(res: tb::GetUserInfoResIdl) -> Result<UserProfile, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("GetUserInfoResIdl 缺少 data".to_owned()))?;
    let user = data
        .user
        .ok_or_else(|| TiebaError::Decode("GetUserInfoResIdl 缺少 data.user".to_owned()))?;

    Ok(UserProfile {
        id: user.id,
        name: user.name,
        nick_name: user.name_show,
        portrait: clean_portrait(&user.portrait),
        gender: user.sex,
        is_vip: user.is_mem != 0,
    })
}

/// 解析用户发布内容响应。
///
/// `is_thread` 决定条目的取法：true 时每个 `post_list` 条目本身是主题帖；
/// false 时条目是「所在主题帖 + 该用户的回复」，把 `content[]` 摊平成多条。
fn parse_user_contents(
    res: tb::UserPostResIdl,
    is_thread: bool,
) -> Result<UserContentPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("UserPostResIdl 缺少 data".to_owned()))?;

    // 协议无独立的作者字段：照 aiotieba 的做法，从首个条目提取作者信息
    let author = data.post_list.first().map(group_author);

    let mut items = Vec::new();
    for group in &data.post_list {
        if is_thread {
            items.push(parse_thread_group(group));
        } else {
            for entry in &group.content {
                items.push(parse_reply_entry(group, entry));
            }
        }
    }
    Ok(UserContentPage { author, items })
}

/// 条目所在帖的作者（`PostInfoList` 的 user_* 字段）。
fn group_author(post: &tb::PostInfoList) -> UserBrief {
    UserBrief {
        id: post.user_id,
        name: post.user_name.clone(),
        nick_name: post.name_show.clone(),
        portrait: clean_portrait(&post.user_portrait),
    }
}

/// 解析主题帖条目（`is_thread=1` 时的 `post_list` 条目）。
fn parse_thread_group(post: &tb::PostInfoList) -> UserContentItem {
    let mut text = String::new();
    for frag in &post.first_post_content {
        text.push_str(&frag.text);
    }
    let mut images = Vec::new();
    let mut origin_images = Vec::new();
    for media in &post.media {
        let thumb = [
            media.big_pic.as_str(),
            media.src_pic.as_str(),
            media.origin_pic.as_str(),
            media.small_pic.as_str(),
        ]
        .into_iter()
        .find(|s| !s.is_empty());
        let origin = [
            media.origin_pic.as_str(),
            media.src_pic.as_str(),
            media.big_pic.as_str(),
            media.small_pic.as_str(),
        ]
        .into_iter()
        .find(|s| !s.is_empty());
        if let Some(url) = thumb {
            images.push(url.to_owned());
            origin_images.push(origin.unwrap_or(url).to_owned());
        }
    }
    UserContentItem {
        forum_id: post.forum_id as i64,
        forum_name: post.forum_name.clone(),
        thread_id: post.thread_id as i64,
        post_id: post.post_id as i64,
        title: post.title.clone(),
        text,
        images,
        origin_images,
        reply_num: post.reply_num as i32,
        view_num: post.freq_num,
        share_num: post.share_num,
        agree: post.agree.as_ref().map_or(0, |agree| agree.agree_num),
        create_time: i64::from(post.create_time),
        is_thread: true,
        author: Some(group_author(post)),
        is_sub_post: false,
    }
}

/// 解析回复条目（`is_thread=0` 时条目 `content[]` 里的一项）。
fn parse_reply_entry(
    group: &tb::PostInfoList,
    entry: &tb::post_info_list::PostInfoContent,
) -> UserContentItem {
    // 摘要形式优先取原图/高清图，缺失时退回 src
    let mut text = String::new();
    let mut images = Vec::new();
    let mut origin_images = Vec::new();
    for frag in &entry.post_content {
        if frag.src.is_empty() {
            text.push_str(&frag.text);
        } else {
            images.push(frag.src.clone());
            origin_images.push(frag.src.clone());
        }
    }
    UserContentItem {
        forum_id: group.forum_id as i64,
        forum_name: group.forum_name.clone(),
        thread_id: group.thread_id as i64,
        post_id: entry.post_id as i64,
        // 服务端仅为回复条目的所在帖标题添加「回复：」前缀
        title: strip_reply_prefix(&group.title),
        text,
        images,
        origin_images,
        // 回复条目自身无统计字段，带所在主题帖的回复数 / 浏览数
        reply_num: group.reply_num as i32,
        view_num: group.freq_num,
        share_num: 0,
        agree: 0,
        create_time: entry.create_time as i64,
        is_thread: false,
        author: Some(group_author(group)),
        is_sub_post: entry.post_type == 1,
    }
}

/// 去掉服务端为回复添加的「回复：」前缀（对照 aiotieba `removeprefix`）。
fn strip_reply_prefix(title: &str) -> String {
    title.strip_prefix("回复：").unwrap_or(title).to_owned()
}

/// portrait 可能带 `?xxx` 附加段：对照 aiotieba，出现 `?` 时截掉末尾 13 个字符。
fn clean_portrait(portrait: &str) -> String {
    if portrait.contains('?') {
        let keep = portrait.chars().count().saturating_sub(13);
        portrait.chars().take(keep).collect()
    } else {
        portrait.to_owned()
    }
}

fn check_uid(uid: i64) -> Result<(), TiebaError> {
    if uid <= 0 {
        return Err(TiebaError::InvalidInput(format!("uid 必须为正数: {uid}")));
    }
    Ok(())
}

fn check_page(page: u32) -> Result<(), TiebaError> {
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;

    fn guest() -> Session {
        Session::default()
    }

    fn logged() -> Session {
        Session {
            creds: Some(fake_creds()),
            ..Session::default()
        }
    }

    #[test]
    fn 回复列表请求字段与参考库一致() {
        let req = build_user_contents_req(guest().common_req(LATEST_VERSION), 7, 3, false, 20);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.uid, 7);
        assert_eq!(d.rn, 20);
        assert_eq!(d.is_thread, 0);
        assert_eq!(d.need_content, 1);
        assert_eq!(d.pn, 3);
        assert_eq!(d.is_view_card, 0);
        let common = d.common.as_ref().unwrap();
        // 旧版本号 "8" 已失效（返回空列表），回复与主题帖都用最新版本号
        assert_eq!(common.client_version, LATEST_VERSION);
        // 游客不带 BDUSS
        assert!(common.bduss.is_empty());
    }

    #[test]
    fn 主题帖列表请求字段与参考库一致() {
        let req = build_user_contents_req(logged().common_req(LATEST_VERSION), 7, 2, true, 0);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.uid, 7);
        assert_eq!(d.rn, 0);
        assert_eq!(d.is_thread, 1);
        assert_eq!(d.need_content, 1);
        assert_eq!(d.pn, 2);
        assert_eq!(d.is_view_card, 1);
        let common = d.common.as_ref().unwrap();
        assert_eq!(common.client_version, LATEST_VERSION);
        // 登录会话的 BDUSS 经 common_req 进入请求
        assert_eq!(common.bduss, "FAKE_BDUSS_FOR_TEST");
    }

    #[test]
    fn 参数越界被拒绝() {
        assert!(check_uid(0).is_err());
        assert!(check_uid(-1).is_err());
        assert!(check_page(0).is_err());
        assert!(POSTS_PAGE_SIZE_RANGE.contains(&1));
        assert!(POSTS_PAGE_SIZE_RANGE.contains(&74));
        assert!(!POSTS_PAGE_SIZE_RANGE.contains(&0));
        assert!(!POSTS_PAGE_SIZE_RANGE.contains(&75));
    }

    fn user_proto(id: i64, name: &str, name_show: &str) -> tb::User {
        tb::User {
            id,
            name: name.to_owned(),
            name_show: name_show.to_owned(),
            portrait: format!("tb.1.{id}/xx"),
            sex: 1,
            is_mem: 1,
            fans_num: 100,
            post_num: 200,
            thread_num: 10,
            intro: "简介".to_owned(),
            tb_age: "3年".to_owned(),
            level_id: 5,
            ..tb::User::default()
        }
    }

    #[test]
    fn 解析用户信息() {
        let res = tb::GetUserInfoResIdl {
            error: None,
            data: Some(tb::get_user_info_res_idl::DataRes {
                user: Some(user_proto(42, "旧名", "昵称")),
            }),
        };
        let profile = parse_user_info(res).unwrap();
        assert_eq!(profile.id, 42);
        assert_eq!(profile.name, "旧名");
        assert_eq!(profile.nick_name, "昵称");
        assert!(profile.is_vip);
        assert_eq!(profile.gender, 1);
        assert_eq!(profile.portrait, "tb.1.42/xx");
    }

    #[test]
    fn 用户信息业务错误() {
        let res = tb::GetUserInfoResIdl {
            error: Some(tb::Error {
                errorno: 5,
                errmsg: "用户不存在".to_owned(),
            }),
            data: None,
        };
        match parse_user_info(res) {
            Err(TiebaError::Api { code: 5, message }) => assert_eq!(message, "用户不存在"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    fn abstract_frag(text: &str, src: &str) -> tb::post_info_list::post_info_content::Abstract {
        tb::post_info_list::post_info_content::Abstract {
            r#type: if src.is_empty() { 0 } else { 3 },
            text: text.to_owned(),
            src: src.to_owned(),
            ..tb::post_info_list::post_info_content::Abstract::default()
        }
    }

    fn reply_group(
        title: &str,
        replies: Vec<tb::post_info_list::PostInfoContent>,
    ) -> tb::PostInfoList {
        tb::PostInfoList {
            forum_id: 3056531,
            forum_name: "csgo".to_owned(),
            thread_id: 100,
            title: title.to_owned(),
            user_id: 42,
            user_name: "旧名".to_owned(),
            name_show: "昵称".to_owned(),
            user_portrait: "tb.1.42/xx".to_owned(),
            reply_num: 3,
            freq_num: 55,
            content: replies,
            ..tb::PostInfoList::default()
        }
    }

    fn reply_entry(post_id: u64, create_time: u64) -> tb::post_info_list::PostInfoContent {
        tb::post_info_list::PostInfoContent {
            post_content: vec![
                abstract_frag("文本", ""),
                abstract_frag("", "https://imgsrc.baidu.com/ab.jpg"),
            ],
            post_id,
            create_time,
            post_type: 0,
        }
    }

    #[test]
    fn 解析回复列表并带上所在吧() {
        let res = tb::UserPostResIdl {
            error: None,
            data: Some(tb::user_post_res_idl::DataRes {
                post_list: vec![reply_group(
                    "回复：原帖标题",
                    vec![
                        reply_entry(200, 1_700_000_000),
                        reply_entry(201, 1_700_000_100),
                    ],
                )],
            }),
        };
        let page = parse_user_contents(res, false).unwrap();
        let author = page.author.as_ref().unwrap();
        assert_eq!(author.id, 42);
        assert_eq!(author.nick_name, "昵称");
        // 组内两条回复摊平成两个条目
        assert_eq!(page.items.len(), 2);
        let first = &page.items[0];
        // 所在吧的 id / 名
        assert_eq!(first.forum_id, 3056531);
        assert_eq!(first.forum_name, "csgo");
        assert_eq!(first.thread_id, 100);
        assert_eq!(first.post_id, 200);
        // 「回复：」前缀被去掉
        assert_eq!(first.title, "原帖标题");
        assert_eq!(first.text, "文本");
        assert_eq!(first.images, vec!["https://imgsrc.baidu.com/ab.jpg"]);
        // 所在主题帖的统计
        assert_eq!(first.reply_num, 3);
        assert_eq!(first.view_num, 55);
        assert_eq!(first.create_time, 1_700_000_000);
        assert!(!first.is_thread);
        // 条目带所在帖的楼主（回复按帖分组时做卡片头部）；楼层回复不是楼中楼
        let owner = first.author.as_ref().unwrap();
        assert_eq!(owner.id, 42);
        assert_eq!(owner.nick_name, "昵称");
        assert!(!first.is_sub_post);
        assert_eq!(page.items[1].post_id, 201);
    }

    #[test]
    fn 回复条目识别楼中楼() {
        let mut sub = reply_entry(300, 1_700_000_200);
        sub.post_type = 1;
        let res = tb::UserPostResIdl {
            error: None,
            data: Some(tb::user_post_res_idl::DataRes {
                post_list: vec![reply_group(
                    "原帖",
                    vec![reply_entry(200, 1_700_000_000), sub],
                )],
            }),
        };
        let page = parse_user_contents(res, false).unwrap();
        assert!(!page.items[0].is_sub_post);
        assert!(page.items[1].is_sub_post);
        // 同一帖的条目带同一个楼主
        assert_eq!(page.items[1].author.as_ref().unwrap().id, 42);
    }

    #[test]
    fn 解析主题帖列表() {
        let mut group = reply_group("我的主题", vec![]);
        group.thread_id = 500;
        group.post_id = 501;
        group.reply_num = 8;
        group.share_num = 2;
        group.create_time = 1_700_000_200;
        group.first_post_content = vec![tb::PbContent {
            text: "正文".to_owned(),
            ..tb::PbContent::default()
        }];
        group.media = vec![tb::Media {
            small_pic: "https://imgsrc.baidu.com/small.jpg".to_owned(),
            ..tb::Media::default()
        }];
        group.agree = Some(tb::Agree {
            agree_num: 7,
            ..tb::Agree::default()
        });
        let res = tb::UserPostResIdl {
            error: None,
            data: Some(tb::user_post_res_idl::DataRes {
                post_list: vec![group],
            }),
        };
        let page = parse_user_contents(res, true).unwrap();
        assert_eq!(page.items.len(), 1);
        let item = &page.items[0];
        assert_eq!(item.thread_id, 500);
        assert_eq!(item.post_id, 501);
        assert_eq!(item.title, "我的主题");
        assert_eq!(item.text, "正文");
        assert_eq!(item.images, vec!["https://imgsrc.baidu.com/small.jpg"]);
        assert_eq!(item.reply_num, 8);
        assert_eq!(item.share_num, 2);
        assert_eq!(item.agree, 7);
        assert!(item.is_thread);
    }

    #[test]
    fn 空列表页没有作者() {
        let res = tb::UserPostResIdl {
            error: None,
            data: Some(tb::user_post_res_idl::DataRes { post_list: vec![] }),
        };
        let page = parse_user_contents(res, false).unwrap();
        assert!(page.author.is_none());
        assert!(page.items.is_empty());
    }

    #[test]
    fn 用户内容业务错误() {
        let res = tb::UserPostResIdl {
            error: Some(tb::Error {
                errorno: 6,
                errmsg: "无权限".to_owned(),
            }),
            data: None,
        };
        assert!(matches!(
            parse_user_contents(res, false),
            Err(TiebaError::Api { code: 6, .. })
        ));
    }

    #[test]
    fn portrait与标题清理() {
        // 参考库行为：带 ? 时精确截掉末尾 13 个字符（"?settled=xxxx" 恰为 13 字符）
        assert_eq!(clean_portrait("tb.1.42/r?settled=xxxx"), "tb.1.42/r");
        assert_eq!(clean_portrait("tb.1.42/r"), "tb.1.42/r");
        assert_eq!(clean_portrait("?"), "");
        assert_eq!(strip_reply_prefix("回复：x"), "x");
        assert_eq!(strip_reply_prefix("x"), "x");
    }
}

// ---------------------------------------------------------------------------
// 用户主页资料（profile）与关注 / 粉丝列表。
//
// - `get_user_profile`：对照 Oolong（GPL-3.0）`user/UserRemoteDataSource.profile`
//   （cmd=303012，protobuf）与 `app/src/main/java/oolong/client/data/user/
//   UserRepository.kt::toUserProfile` 的字段映射；请求里补充的
//   has_plist / is_guest / rn / q_type 等字段号来自 Oolong 的
//   `proto/Profile/ProfileRequestData.proto`。TiebaDesktop（MIT）
//   `tieba_apis.py::get_user_profile` 同接口，走同一命令号。
// - `get_followed_users`（`c/u/follow/followList`）与 `get_fans`（`c/u/fans/page`）：
//   对照 Oolong `UserRemoteDataSource.follows` / `fans`（App 盐签名表单通道）：公共参数
//   取 Oolong `CommonParams.form` 的会话段（登录时带 `BDUSS` 与 `stoken`），游客不带；
//   Oolong 另带的设备参数与 `z_id` 本项目不发。响应字段见 `UserService.kt` 的
//   `FollowListResponse` / `FansResponse` / `ListedUser`，映射对照 `UserRepository.toListedUser`。
// ---------------------------------------------------------------------------

/// 关注 / 粉丝列表的接口路径。
const PATH_FOLLOW_LIST: &str = "/c/u/follow/followList";
/// 粉丝列表的接口路径。
const PATH_FANS: &str = "/c/u/fans/page";

/// `get_user_profile` 的命令号。
const CMD_PROFILE: u32 = 303012;
/// `get_user_profile` 的接口路径。
const PATH_PROFILE: &str = "/c/u/user/profile";

/// 用户主页资料（`get_user_profile`）。
///
/// 统计与生日、大神、吧主等字段一一对应 Oolong `toUserProfile` 的映射；
/// 等级取 `level_id` / `level_name`（参考库的映射没带等级名，这里一并给出）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserHome {
    /// 用户 id。
    pub id: i64,
    /// 用户名（可能为空）。
    pub name: String,
    /// 昵称（与服务端一致，未区分时为空串）。
    pub nick_name: String,
    /// 头像 portrait 标识。
    pub portrait: String,
    /// 简介。
    pub intro: String,
    /// 性别：0 未知 / 1 男 / 2 女。
    pub sex: i32,
    /// 贴吧 uid 字符串（可能为空）。
    pub tieba_uid: String,
    /// ip 归属地（可能为空）。
    pub ip_location: String,
    /// 吧龄展示文本。
    pub tb_age: String,
    /// 用户等级。
    pub level_id: i32,
    /// 等级名（可能为空）。
    pub level_name: String,
    /// 关注数（concern_num）。
    pub follow_count: i64,
    /// 粉丝数（fans_num）。
    pub fan_count: i64,
    /// 获赞总数（total_agree_num）。
    pub agree_count: i64,
    /// 主题帖数（thread_num）。
    pub thread_count: i64,
    /// 回复数（post_num）。
    pub post_count: i64,
    /// 关注的吧数（my_like_num）。
    pub forum_count: i64,
    /// 查看者是否已关注该用户（has_concerned）。
    pub followed: bool,
    /// 吧主头衔描述（bazhu_grade.desc，无则为空）。
    pub bazhu_title: String,
    /// 大神领域（new_god_data.field_name，仅 status 非 0 时有效）。
    pub god_field: String,
    /// 生日（Unix 秒；未公开为 0）。
    pub birthday_time: i64,
    /// 是否公开生日。
    pub birthday_shown: bool,
    /// 同响应里带出的「最近发帖」列表（协议的 post_list）。
    pub recent_posts: Vec<UserContentItem>,
}

/// 关注 / 粉丝列表里的一个用户（对应 Oolong `ListedUser`）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListedUser {
    /// 用户 id。
    pub id: i64,
    /// 用户名。
    pub name: String,
    /// 昵称（与用户名相同时置空，对照 Oolong 的映射）。
    pub nick_name: String,
    /// 头像 portrait 标识。
    pub portrait: String,
    /// 简介（服务端默认占位句会置空，对照 Oolong 的映射）。
    pub intro: String,
    /// 查看者是否已关注该用户（has_concerned）。
    pub followed: bool,
}

/// 关注 / 粉丝列表页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserListPage {
    /// 是否还有下一页。
    pub has_more: bool,
    /// 本页条目。
    pub items: Vec<ListedUser>,
}

/// Oolong `toListedUser` 里视为「服务端默认签名」的原句，映射时置空。
const DEFAULT_INTRO: &str = "签名是一种态度，我想我可以更酷";

/// 构造用户主页请求（纯函数），对照 Oolong `UserRemoteDataSource.profile`。
///
/// `viewer` 为当前登录用户 id（游客为 `None`）：查别人时目标 uid 走 `friend_uid`、
/// `is_guest=1`；查自己时目标 uid 走 `uid`、`is_guest=0`。stoken 参照
/// TiebaDesktop 放进 `common.stoken`（Oolong 以独立字段发送，本项目 protobuf
/// 通道只有一个部件）。
fn build_profile_req(common: tb::CommonReq, uid: i64, viewer: Option<i64>) -> tb::ProfileReqIdl {
    let is_self = viewer == Some(uid);
    tb::ProfileReqIdl {
        data: Some(tb::profile_req_idl::DataReq {
            uid: if is_self { uid } else { viewer.unwrap_or(0) },
            need_post_count: 1,
            friend_uid: if is_self { 0 } else { uid },
            friend_uid_portrait: String::new(),
            is_guest: if is_self { 0 } else { 1 },
            has_plist: 1,
            is_from_usercenter: 1,
            page: 1,
            pn: 1,
            q_type: 0,
            rn: 20,
            common: Some(common),
            ..tb::profile_req_idl::DataReq::default()
        }),
    }
}

/// 拉取指定用户的主页资料（游客可查公开用户）。
///
/// 请求固定 `pn=1`、`rn=20`、`has_plist=1`、`is_from_usercenter=1`
/// （对照 Oolong）；同一响应里的 `post_list` 解析为「最近发帖」。
/// 公共参数带 stoken（有则带，见 `Session::common_req_with_stoken`）。
pub async fn get_user_profile(
    client: &ApiClient,
    session: &Session,
    uid: i64,
) -> Result<UserHome, TiebaError> {
    check_uid(uid)?;
    let viewer = session.user.as_ref().map(|info| info.uid);
    let req = build_profile_req(session.common_req_with_stoken(LATEST_VERSION), uid, viewer);
    let res_bytes = client
        .proto(CMD_PROFILE, PATH_PROFILE, req.encode_to_vec())
        .await?;
    let res = tb::ProfileResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("ProfileResIdl: {err}")))?;
    parse_user_home(res)
}

/// 拉取指定用户关注的用户列表（`c/u/follow/followList`，App 盐签名表单通道）。
///
/// `page` 从 1 起；服务端只让看到对方允许公开的部分，登录态带凭据
/// （否则 `has_concerned` 对登录用户恒为 0，「我是否已关注」会一直显示未关注）。
/// `has_more` 为字符串 `"0"/"1"`（Oolong 按 `== "1"` 判断）。
pub async fn get_followed_users(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<UserListPage, TiebaError> {
    check_uid(uid)?;
    check_page(page)?;
    let form = build_list_form(session, uid, page);
    let value = client.app_form(PATH_FOLLOW_LIST, &form).await?;
    parse_user_list(&value, ListSource::FollowList)
}

/// 拉取指定用户的粉丝列表（`c/u/fans/page`，App 盐签名表单通道）。
///
/// `page` 从 1 起；`has_more` 在响应的 `page.has_more`。登录态带凭据，同上一个接口。
pub async fn get_fans(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<UserListPage, TiebaError> {
    check_uid(uid)?;
    check_page(page)?;
    let form = build_list_form(session, uid, page);
    let value = client.app_form(PATH_FANS, &form).await?;
    parse_user_list(&value, ListSource::Fans)
}

/// 关注 / 粉丝列表的来源（决定列表与 `has_more` 的读取位置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListSource {
    /// `c/u/follow/followList`：列表在顶层 `follow_list`，`has_more` 也在顶层。
    FollowList,
    /// `c/u/fans/page`：列表在 `user_list`，`has_more` 在 `page.has_more`。
    Fans,
}

impl ListSource {
    /// 列表所在的键。
    fn list_key(self) -> &'static str {
        match self {
            ListSource::FollowList => "follow_list",
            ListSource::Fans => "user_list",
        }
    }

    /// `has_more` 所在的位置。
    fn has_more(self, value: &serde_json::Value) -> Option<&serde_json::Value> {
        match self {
            ListSource::FollowList => value.get("has_more"),
            ListSource::Fans => value.get("page").and_then(|page| page.get("has_more")),
        }
    }

    /// 报错时用来指明是哪个接口。
    fn label(self) -> &'static str {
        match self {
            ListSource::FollowList => "followList",
            ListSource::Fans => "fans",
        }
    }
}

/// 构造列表请求表单（纯函数），对照 Oolong：公共参数的会话段（登录时 `BDUSS` / `stoken`）
/// 加业务参数 `uid` 与 `pn`；其余公共参数（`_client_type` / `_client_version`）与 `sign`
/// 由 http 层补齐。
fn build_list_form(session: &Session, uid: i64, page: u32) -> Vec<(String, String)> {
    let mut form = session.cred_form();
    form.push(("uid".to_owned(), uid.to_string()));
    form.push(("pn".to_owned(), page.to_string()));
    form
}

/// 解析用户主页响应（纯函数）。
fn parse_user_home(res: tb::ProfileResIdl) -> Result<UserHome, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("ProfileResIdl 缺少 data".to_owned()))?;
    let user = data
        .user
        .ok_or_else(|| TiebaError::Decode("ProfileResIdl 缺少 data.user".to_owned()))?;
    // 大神领域：status 非 0 且 field_name 非空才有效（Oolong 同义）
    let god_field = user
        .new_god_data
        .filter(|god| god.status != 0)
        .map(|god| god.field_name)
        .filter(|field| !field.is_empty())
        .unwrap_or_default();
    let recent_posts = data.post_list.iter().map(parse_thread_group).collect();
    Ok(UserHome {
        id: user.id,
        name: user.name.clone(),
        nick_name: if user.name_show == user.name {
            String::new()
        } else {
            user.name_show.clone()
        },
        portrait: clean_portrait(&user.portrait),
        intro: user.intro.clone(),
        sex: user.sex,
        tieba_uid: user.tieba_uid.clone(),
        ip_location: user.ip_address.clone(),
        tb_age: user.tb_age.clone(),
        // 主页响应的 level_id 常为 0，等级放在 user_growth.level_id（字段 137，
        // aiotieba / Oolong 的 User.proto 都有定义，但两者均未在解析里映射）
        level_id: if user.level_id == 0 {
            user.user_growth.map_or(0, |growth| growth.level_id as i32)
        } else {
            user.level_id
        },
        level_name: user.level_name.clone(),
        follow_count: i64::from(user.concern_num),
        fan_count: i64::from(user.fans_num),
        agree_count: i64::from(user.total_agree_num),
        thread_count: i64::from(user.thread_num),
        post_count: i64::from(user.post_num),
        forum_count: i64::from(user.my_like_num),
        followed: user.has_concerned != 0,
        bazhu_title: user.bazhu_grade.unwrap_or_default().desc,
        god_field,
        birthday_time: user.birthday_info.map_or(0, |info| info.birthday_time),
        birthday_shown: user
            .birthday_info
            .is_some_and(|info| info.birthday_show_status != 0),
        recent_posts,
    })
}

/// 解析关注 / 粉丝列表响应（纯函数）。
///
/// 列表为空串 / 缺失按空页处理（服务端对空列表会回空串）。但列表键与 `has_more`
/// 都不存在时，说明响应不是这个接口的正常形态（登录过期、风控页等），
/// 按响应异常处理，不当成「没有人」。
fn parse_user_list(
    value: &serde_json::Value,
    source: ListSource,
) -> Result<UserListPage, TiebaError> {
    let has_more_raw = source.has_more(value);
    let list = value.get(source.list_key());
    if list.is_none() && has_more_raw.is_none() {
        return Err(TiebaError::Decode(format!(
            "{} 响应既没有 {} 也没有 has_more",
            source.label(),
            source.list_key()
        )));
    }
    let has_more = has_more_raw.is_some_and(|raw| json_i64(Some(raw)) != 0);
    let items = match list {
        Some(serde_json::Value::Array(entries)) => entries.iter().map(parse_listed_user).collect(),
        _ => Vec::new(),
    };
    Ok(UserListPage { has_more, items })
}

/// 解析列表里的一个用户（对照 Oolong `toListedUser`）。
fn parse_listed_user(entry: &serde_json::Value) -> ListedUser {
    let name = json_str(entry.get("name"));
    let name_show = json_str(entry.get("name_show"));
    let intro = json_str(entry.get("intro"));
    ListedUser {
        id: json_i64(entry.get("id")),
        nick_name: if name_show == name {
            String::new()
        } else {
            name_show
        },
        name,
        portrait: clean_portrait(&json_str(entry.get("portrait"))),
        // 服务端的默认签名置空：它对任何用户都一样，不携带信息
        intro: if intro == DEFAULT_INTRO {
            String::new()
        } else {
            intro
        },
        followed: json_i64(entry.get("has_concerned")) != 0,
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    fn guest() -> Session {
        Session::default()
    }

    #[test]
    fn 游客查别人走friend_uid且is_guest为1() {
        let req = build_profile_req(guest().common_req(LATEST_VERSION), 15540168, None);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.uid, 0);
        assert_eq!(d.friend_uid, 15540168);
        assert_eq!(d.is_guest, 1);
        assert_eq!(d.need_post_count, 1);
        assert_eq!(d.has_plist, 1);
        assert_eq!(d.is_from_usercenter, 1);
        assert_eq!(d.page, 1);
        assert_eq!(d.pn, 1);
        assert_eq!(d.rn, 20);
        assert_eq!(d.common.as_ref().unwrap().client_version, LATEST_VERSION);
    }

    #[test]
    fn 登录查自己走uid且is_guest为0() {
        let session = Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                ..Default::default()
            }),
            ..Session::default()
        };
        let req = build_profile_req(session.common_req_with_stoken(LATEST_VERSION), 42, Some(42));
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.uid, 42);
        assert_eq!(d.friend_uid, 0);
        assert_eq!(d.is_guest, 0);
        // TiebaDesktop 把 stoken 放进 common
        assert_eq!(d.common.as_ref().unwrap().stoken, "FAKE_STOKEN_FOR_TEST");
    }

    #[test]
    fn 登录查别人时两者都带() {
        let session = Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                ..Default::default()
            }),
            ..Session::default()
        };
        let req = build_profile_req(
            session.common_req_with_stoken(LATEST_VERSION),
            15540168,
            Some(42),
        );
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.uid, 42);
        assert_eq!(d.friend_uid, 15540168);
        assert_eq!(d.is_guest, 1);
    }

    fn home_user() -> tb::User {
        tb::User {
            id: 15540168,
            name: "旧名".to_owned(),
            name_show: "旧名".to_owned(),
            portrait: "tb.1.15540168/xx?settled=xxxx".to_owned(),
            intro: "简介内容".to_owned(),
            sex: 2,
            tieba_uid: "tbuid".to_owned(),
            ip_address: "山东".to_owned(),
            tb_age: "10年".to_owned(),
            level_id: 9,
            level_name: "黄金".to_owned(),
            fans_num: 1234,
            concern_num: 56,
            total_agree_num: 88_999,
            thread_num: 111,
            post_num: 22_222,
            my_like_num: 33,
            has_concerned: 1,
            bazhu_grade: Some(tb::user::BazhuSign {
                desc: "吧主".to_owned(),
                level: "3".to_owned(),
            }),
            new_god_data: Some(tb::user::NewGodInfo {
                status: 1,
                field_name: "CSGO".to_owned(),
            }),
            birthday_info: Some(tb::user::BirthdayInfo {
                birthday_time: 631_123_200,
                birthday_show_status: 1,
            }),
            ..tb::User::default()
        }
    }

    #[test]
    fn 解析用户主页() {
        let mut group = tb::PostInfoList {
            thread_id: 900,
            title: "标题".to_owned(),
            ..tb::PostInfoList::default()
        };
        group.first_post_content = vec![tb::PbContent {
            text: "正文".to_owned(),
            ..tb::PbContent::default()
        }];
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes {
                user: Some(home_user()),
                post_list: vec![group],
                ..tb::profile_res_idl::DataRes::default()
            }),
        };
        let home = parse_user_home(res).unwrap();
        assert_eq!(home.id, 15540168);
        // 昵称与用户名相同时置空（Oolong 同义）
        assert!(home.nick_name.is_empty());
        assert_eq!(home.portrait, "tb.1.15540168/xx");
        assert_eq!(home.intro, "简介内容");
        assert_eq!(home.sex, 2);
        assert_eq!(home.ip_location, "山东");
        assert_eq!(home.tb_age, "10年");
        assert_eq!(home.level_id, 9);
        assert_eq!(home.level_name, "黄金");
        assert_eq!(home.fan_count, 1234);
        assert_eq!(home.follow_count, 56);
        assert_eq!(home.agree_count, 88_999);
        assert_eq!(home.thread_count, 111);
        assert_eq!(home.post_count, 22_222);
        assert_eq!(home.forum_count, 33);
        assert!(home.followed);
        assert_eq!(home.bazhu_title, "吧主");
        assert_eq!(home.god_field, "CSGO");
        assert_eq!(home.birthday_time, 631_123_200);
        assert!(home.birthday_shown);
        // 最近发帖来自同一响应的 post_list
        assert_eq!(home.recent_posts.len(), 1);
        assert_eq!(home.recent_posts[0].thread_id, 900);
        assert_eq!(home.recent_posts[0].text, "正文");
    }

    #[test]
    fn 主页缺字段给默认值() {
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes {
                user: Some(tb::User {
                    id: 1,
                    ..tb::User::default()
                }),
                post_list: vec![],
                ..tb::profile_res_idl::DataRes::default()
            }),
        };
        let home = parse_user_home(res).unwrap();
        assert_eq!(home.id, 1);
        assert!(!home.followed);
        assert_eq!(home.birthday_time, 0);
        assert!(!home.birthday_shown);
        assert!(home.bazhu_title.is_empty());
        assert!(home.god_field.is_empty());
        assert!(home.recent_posts.is_empty());
    }

    #[test]
    fn 大神status为0时领域置空() {
        let mut user = home_user();
        user.new_god_data = Some(tb::user::NewGodInfo {
            status: 0,
            field_name: "不该出现".to_owned(),
        });
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes {
                user: Some(user),
                post_list: vec![],
                ..tb::profile_res_idl::DataRes::default()
            }),
        };
        assert!(parse_user_home(res).unwrap().god_field.is_empty());
    }

    #[test]
    fn 主页业务错误() {
        let res = tb::ProfileResIdl {
            error: Some(tb::Error {
                errorno: 350004,
                errmsg: "用户不存在".to_owned(),
            }),
            data: None,
        };
        assert!(matches!(
            parse_user_home(res),
            Err(TiebaError::Api { code: 350004, .. })
        ));
    }

    #[test]
    fn 缺用户数据时报错() {
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes::default()),
        };
        assert!(matches!(parse_user_home(res), Err(TiebaError::Decode(_))));
    }

    #[test]
    fn 列表请求登录带凭据游客只带业务参数() {
        // 游客：只有业务参数
        assert_eq!(
            build_list_form(&guest(), 15540168, 2),
            vec![
                ("uid".to_owned(), "15540168".to_owned()),
                ("pn".to_owned(), "2".to_owned()),
            ]
        );
        // 登录：公共参数的会话段在前（Oolong CommonParams.form），BDUSS 与 stoken 都带
        let session = Session {
            creds: Some(fake_creds()),
            ..Session::default()
        };
        assert_eq!(
            build_list_form(&session, 15540168, 2),
            vec![
                ("BDUSS".to_owned(), "FAKE_BDUSS_FOR_TEST".to_owned()),
                ("stoken".to_owned(), "FAKE_STOKEN_FOR_TEST".to_owned()),
                ("uid".to_owned(), "15540168".to_owned()),
                ("pn".to_owned(), "2".to_owned()),
            ]
        );
    }

    #[test]
    fn 解析关注列表() {
        let value = json!({
            "has_more": "1",
            "follow_list": [
                {"id": "7", "name": "甲", "name_show": "甲", "portrait": "tb.1.7/x",
                 "intro": DEFAULT_INTRO, "has_concerned": "0"},
                {"id": 8, "name": "乙", "name_show": "乙昵称", "portrait": "tb.1.8/y",
                 "intro": "个性签名", "has_concerned": 1},
            ],
        });
        let page = parse_user_list(&value, ListSource::FollowList).unwrap();
        assert!(page.has_more);
        assert_eq!(page.items.len(), 2);
        let first = &page.items[0];
        assert_eq!(first.id, 7);
        // 昵称与用户名相同 / 默认签名：置空
        assert!(first.nick_name.is_empty());
        assert!(first.intro.is_empty());
        assert!(!first.followed);
        let second = &page.items[1];
        assert_eq!(second.nick_name, "乙昵称");
        assert_eq!(second.intro, "个性签名");
        assert!(second.followed);
    }

    #[test]
    fn 解析粉丝列表() {
        let value = json!({
            "page": {"has_more": "0"},
            "user_list": [
                {"id": 9, "name": "丙", "name_show": "丙昵称", "portrait": "tb.1.9/z",
                 "intro": "", "has_concerned": "1"},
            ],
        });
        let page = parse_user_list(&value, ListSource::Fans).unwrap();
        assert!(!page.has_more);
        assert_eq!(page.items.len(), 1);
        assert!(page.items[0].followed);
        assert_eq!(page.items[0].portrait, "tb.1.9/z");
    }

    #[test]
    fn 列表为空串或缺失但有分页信息按空页() {
        let page = parse_user_list(
            &json!({"has_more": 0, "follow_list": ""}),
            ListSource::FollowList,
        )
        .unwrap();
        assert!(page.items.is_empty());
        assert!(!page.has_more);
        // 列表键缺失但 has_more 在：正常的空页
        let page = parse_user_list(&json!({"has_more": "0"}), ListSource::FollowList).unwrap();
        assert!(page.items.is_empty());
        let page = parse_user_list(
            &json!({"page": {"current_page": 3, "has_more": "1"}}),
            ListSource::Fans,
        )
        .unwrap();
        assert!(page.items.is_empty());
        assert!(page.has_more);
    }

    #[test]
    fn 列表认不出的响应形态是异常而不是空页() {
        // 既没有列表键也没有 has_more：登录过期 / 风控后的其他形态，不能当成「没有人」
        assert!(matches!(
            parse_user_list(&json!({}), ListSource::FollowList),
            Err(TiebaError::Decode(_))
        ));
        assert!(matches!(
            parse_user_list(&json!({"error": {"errno": 1}}), ListSource::Fans),
            Err(TiebaError::Decode(_))
        ));
        // page 在但里面没有 has_more、也没有列表：同样认不出
        assert!(matches!(
            parse_user_list(&json!({"page": {"current_page": "1"}}), ListSource::Fans),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 主页等级回退到user_growth() {
        // 主页响应的 level_id 常为 0，等级在 user_growth.level_id
        let mut user = tb::User {
            id: 1,
            level_id: 0,
            ..tb::User::default()
        };
        user.user_growth = Some(tb::user::UserGrowth { level_id: 12 });
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes {
                user: Some(user),
                ..tb::profile_res_idl::DataRes::default()
            }),
        };
        assert_eq!(parse_user_home(res).unwrap().level_id, 12);
        // level_id 非 0 时不回退
        let mut user = home_user();
        user.user_growth = Some(tb::user::UserGrowth { level_id: 1 });
        let res = tb::ProfileResIdl {
            error: None,
            data: Some(tb::profile_res_idl::DataRes {
                user: Some(user),
                ..tb::profile_res_idl::DataRes::default()
            }),
        };
        assert_eq!(parse_user_home(res).unwrap().level_id, 9);
    }

    #[test]
    fn 列表参数越界被拒绝() {
        // 构造请求前的参数校验，不发网络请求
        assert!(check_uid(0).is_err());
        assert!(check_uid(-1).is_err());
        assert!(check_page(0).is_err());
    }
}
