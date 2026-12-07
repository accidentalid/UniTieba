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
//! `UserThreads` 一致，这里统一摊平成条目列表。
//!
//! 分页注意：`UserPostResIdl` 不带任何分页字段（无 has_more / 总页数），
//! 翻页以「某页返回空条目」为准。

use prost::Message;
use serde::Serialize;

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
    /// 图片链接（回复取内容碎片里的图，主题帖取 media 小图）。
    pub images: Vec<String>,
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
    let author = data.post_list.first().map(|post| UserBrief {
        id: post.user_id,
        name: post.user_name.clone(),
        nick_name: post.name_show.clone(),
        portrait: clean_portrait(&post.user_portrait),
    });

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

/// 解析主题帖条目（`is_thread=1` 时的 `post_list` 条目）。
fn parse_thread_group(post: &tb::PostInfoList) -> UserContentItem {
    let mut text = String::new();
    for frag in &post.first_post_content {
        text.push_str(&frag.text);
    }
    let mut images = Vec::new();
    for media in &post.media {
        if !media.small_pic.is_empty() {
            images.push(media.small_pic.clone());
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
        reply_num: post.reply_num as i32,
        view_num: post.freq_num,
        share_num: post.share_num,
        agree: post.agree.as_ref().map_or(0, |agree| agree.agree_num),
        create_time: i64::from(post.create_time),
        is_thread: true,
    }
}

/// 解析回复条目（`is_thread=0` 时条目 `content[]` 里的一项）。
fn parse_reply_entry(
    group: &tb::PostInfoList,
    entry: &tb::post_info_list::PostInfoContent,
) -> UserContentItem {
    // 摘要形式不区分图像类型，图像以 src 标记（与 aiotieba Contents_up 一致）
    let mut text = String::new();
    let mut images = Vec::new();
    for frag in &entry.post_content {
        if frag.src.is_empty() {
            text.push_str(&frag.text);
        } else {
            images.push(frag.src.clone());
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
        // 回复条目自身无统计字段，带所在主题帖的回复数 / 浏览数
        reply_num: group.reply_num as i32,
        view_num: group.freq_num,
        share_num: 0,
        agree: 0,
        create_time: entry.create_time as i64,
        is_thread: false,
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
        assert_eq!(page.items[1].post_id, 201);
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
