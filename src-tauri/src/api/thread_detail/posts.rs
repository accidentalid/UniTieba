//! 帖子详情接口 `get_posts`（cmd=302001，路径 `/c/f/pb/page`，游客可读）。
//!
//! 必须使用旧版客户端版本号（[`crate::consts::LEGACY_VERSION`]）。
//! 请求字段与解析逻辑对照 aiotieba `api/get_posts`（The Unlicense）：
//! - 页大小范围 [2, 30]（`client.py::get_posts` 的 `check_rn(rn, 2, 30)`）；
//! - `with_comments = true` 时附带楼中楼预览（`floor_rn = 4`、按点赞排序，
//!   为 `client.py` 的默认 `comment_rn` / `comment_sort_by_agree`）；
//! - 楼层作者从响应的 `user_list` 里按 user_id 建索引取回；
//! - 首楼正文在 `thread.origin_thread_info` 里，首个 @ 碎片是作者自我提及需丢弃，
//!   图片在 `media` 字段、视频 / 语音单独字段（对照 `Contents_pt`）。
//! - 投票贴（`poll_info`）与分享帖的 `share_origin` 本轮不解析。

use std::collections::HashMap;

use prost::Message;
use serde::{Deserialize, Serialize};

use crate::api::thread_detail::comments::{Comment, finish_comment, parse_sub_post};
use crate::api::thread_detail::content::{
    ContentFragment, ForumCard, UserCard, build_forum, build_fragments, build_user, fragments_text,
    hash_url, image_hash, signature_text,
};
use crate::consts::LEGACY_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_posts` 的命令号。
const CMD: u32 = 302001;

/// 接口路径。
const PATH: &str = "/c/f/pb/page";

/// 协议允许的单页条数范围（对照 `check_rn(rn, 2, 30)`）。
const PAGE_SIZE_RANGE: std::ops::RangeInclusive<u32> = 2..=30;

/// 楼中楼预览条数（`client.py::get_posts` 的默认 `comment_rn = 4`）。
const COMMENT_RN: i32 = 4;

/// 楼中楼预览按点赞数排序（默认 `comment_sort_by_agree = true`）。
const COMMENT_SORT_BY_AGREE: bool = true;

/// 楼层排序方式（取值对照 aiotieba `enums.PostSortType`）。
///
/// 传给前端时序列化为 `"asc"` / `"desc"` / `"hot"`；也是命令参数，故可反序列化。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum PostSort {
    /// 按时间正序。
    Asc = 0,
    /// 按时间倒序。
    Desc = 1,
    /// 热门序。
    Hot = 2,
}

/// 主题帖头部信息（对照 aiotieba `Thread_p` 的常用字段）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadMeta {
    /// 主题帖 tid。
    pub id: i64,
    /// 标题。
    pub title: String,
    /// 楼主。
    pub author: UserCard,
    /// 楼主 user_id。
    pub author_id: i64,
    /// 首楼 pid。
    pub first_post_id: i64,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
    /// 浏览数。
    pub view_num: i64,
    /// 回复数。
    pub reply_num: i64,
    /// 分享数。
    pub share_num: i64,
    /// 点赞数。
    pub agree: i64,
    /// 点踩数。
    pub disagree: i64,
    /// 收藏数。
    pub collect_num: i64,
    /// 是否分享帖（分享帖的首楼内容本轮不解析）。
    pub is_share: bool,
    /// 是否精华帖。
    pub is_good: bool,
    /// 是否置顶帖。
    pub is_top: bool,
    /// 当前账号是否已收藏（登录态才有意义；`collect_status` 非 0 即已收藏，
    /// 与 Oolong `ThreadRepository` 的判定一致）。
    pub is_favorited: bool,
    /// 首楼正文内容碎片（对照 aiotieba `Thread_p.contents`；分享帖为空）。
    pub contents: Vec<ContentFragment>,
}

/// 帖子详情页的分页信息（对照 aiotieba `Page_p`；`has_more` / `has_prev`
/// 取 proto 原始字段）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PostsPageInfo {
    /// 页大小。
    pub page_size: u32,
    /// 当前页码（服务端从 0 开始计第 1 页）。
    pub current_page: u32,
    /// 总页数。
    pub total_page: u32,
    /// 是否还有下一页。
    pub has_more: bool,
    /// 是否有上一页。
    pub has_prev: bool,
}

/// 楼层信息（对照 aiotieba `Post` 的常用字段）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    /// 楼层 pid。
    pub id: i64,
    /// 楼层数。
    pub floor: i64,
    /// 楼层作者。
    pub author: UserCard,
    /// 楼层作者 user_id。
    pub author_id: i64,
    /// 正文内容碎片。
    pub contents: Vec<ContentFragment>,
    /// 正文纯文本摘要（带小尾巴时以换行接在小尾巴前，对照 aiotieba `Post.text`）。
    pub text: String,
    /// 小尾巴文本。
    pub sign: String,
    /// 点赞数。
    pub agree: i64,
    /// 当前账号是否已点赞（登录态才有意义）。
    pub has_agree: bool,
    /// 点踩数。
    pub disagree: i64,
    /// 楼中楼数。
    pub reply_num: i64,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
    /// 是否楼主。
    pub is_thread_author: bool,
    /// 楼中楼预览（仅 `with_comments = true` 时非空）。
    pub comments: Vec<Comment>,
}

/// 帖子详情（线程看帖页一页的数据）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadDetail {
    /// 主题帖头部信息。
    pub thread: ThreadMeta,
    /// 吧信息（PbPage 响应不带吧头像，头像需另查吧信息）。
    pub forum: ForumCard,
    /// 分页信息。
    pub page: PostsPageInfo,
    /// 本页楼层。
    pub posts: Vec<Post>,
}

/// 拉取主题帖内回复（楼层列表）。
///
/// `page` 从 1 起；`page_size` 范围 [2, 30]。
/// `with_comments = true` 时每层附带高赞楼中楼预览（需要登录态时由服务端决定，
/// 游客请求也能带该参数）。公共请求参数统一经 [`Session::common_req`] 构造
/// （游客时 BDUSS 为空串）。
///
/// `anchor_pid = Some(pid)` 时按楼层定位（对照 Oolong `ThreadCursor.Anchor` →
/// `ThreadRemoteDataSource.page` 的 `postId`）：请求里页码传 0 并带上该层 pid，
/// 服务端返回这一层所在的那一页，`page` 不参与。
#[allow(clippy::too_many_arguments)] // 参数与 aiotieba client.get_posts 一一对应
pub async fn get_posts(
    client: &ApiClient,
    session: &Session,
    tid: i64,
    page: u32,
    page_size: u32,
    sort: PostSort,
    only_thread_author: bool,
    with_comments: bool,
    anchor_pid: Option<i64>,
) -> Result<ThreadDetail, TiebaError> {
    let req = build_request(
        session,
        tid,
        page,
        page_size,
        sort,
        only_thread_author,
        with_comments,
        anchor_pid,
    )?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;

    let res = tb::PbPageResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("PbPageResIdl: {err}")))?;

    parse_thread_detail(res)
}

/// 构造请求消息并校验参数。
#[allow(clippy::too_many_arguments)]
fn build_request(
    session: &Session,
    tid: i64,
    page: u32,
    page_size: u32,
    sort: PostSort,
    only_thread_author: bool,
    with_comments: bool,
    anchor_pid: Option<i64>,
) -> Result<tb::PbPageReqIdl, TiebaError> {
    if !PAGE_SIZE_RANGE.contains(&page_size) {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 {PAGE_SIZE_RANGE:?} 内: {page_size}"
        )));
    }
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    let anchor_pid = anchor_pid.unwrap_or(0);
    if anchor_pid < 0 {
        return Err(TiebaError::InvalidInput(format!(
            "anchor_pid 必须为正数或 0: {anchor_pid}"
        )));
    }
    // 按楼层定位时页码传 0，由服务端决定返回哪一页
    let pn = if anchor_pid == 0 {
        i32::try_from(page)
            .map_err(|_| TiebaError::InvalidInput(format!("page 超出范围: {page}")))?
    } else {
        0
    };

    Ok(tb::PbPageReqIdl {
        data: Some(tb::pb_page_req_idl::DataReq {
            kz: tid,
            pn,
            pid: anchor_pid,
            rn: page_size as i32,
            r: sort as i32,
            lz: i32::from(only_thread_author),
            with_floor: i32::from(with_comments),
            floor_sort_type: i32::from(COMMENT_SORT_BY_AGREE),
            floor_rn: COMMENT_RN,
            // 注意：proto 字段名 `_client_type` / `_client_version` 经 prost 生成后
            // 去掉了前导下划线（wire 字段号不受影响）。
            // 登录态的 BDUSS 也经 common_req 进入请求（with_comments 需要）。
            common: Some(session.common_req(LEGACY_VERSION)),
        }),
    })
}

/// 把响应消息归一化为 DTO（对照 aiotieba `Posts.from_proto`）。
fn parse_thread_detail(res: tb::PbPageResIdl) -> Result<ThreadDetail, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("PbPageResIdl 缺少 data".to_owned()))?;

    let forum = build_forum(&data.forum.unwrap_or_default());
    let thread_proto = data.thread.unwrap_or_default();
    let page_proto = data.page.unwrap_or_default();

    let thread_author_id = thread_proto.author.as_ref().map_or(0, |user| user.id);
    let is_share = thread_proto.is_share_thread != 0;
    // 非分享帖的首楼正文在 origin_thread_info；分享帖内容结构不同，本轮留空
    let first_floor_contents = if is_share {
        Vec::new()
    } else {
        thread_proto
            .origin_thread_info
            .as_ref()
            .map_or(Vec::new(), build_thread_fragments)
    };

    let thread = ThreadMeta {
        id: thread_proto.id,
        title: thread_proto.title.clone(),
        author: thread_proto
            .author
            .as_ref()
            .map(build_user)
            .unwrap_or_default(),
        author_id: thread_author_id,
        first_post_id: thread_proto.post_id,
        create_time: i64::from(thread_proto.create_time),
        view_num: data.thread_freq_num.max(0),
        reply_num: i64::from(thread_proto.reply_num),
        share_num: i64::from(thread_proto.share_num),
        agree: thread_proto
            .agree
            .as_ref()
            .map_or(0, |agree| agree.agree_num),
        disagree: thread_proto
            .agree
            .as_ref()
            .map_or(0, |agree| agree.disagree_num),
        collect_num: i64::from(thread_proto.collect_num),
        is_share,
        is_good: thread_proto.is_good != 0,
        is_top: thread_proto.is_top != 0,
        is_favorited: thread_proto.collect_status != 0,
        contents: first_floor_contents,
    };

    // 楼层作者通常在 user_list 里（thread 内嵌的 author 只剩 id）
    let users: HashMap<i64, UserCard> = data
        .user_list
        .iter()
        .map(|user| (user.id, build_user(user)))
        .collect();

    // chat_content.bot_uk 非空的是 AI 聊天楼层，跳过（对照 aiotieba）
    let posts = data
        .post_list
        .iter()
        .filter(|post| {
            post.chat_content
                .as_ref()
                .is_none_or(|chat| chat.bot_uk.is_empty())
        })
        .map(|post| build_post(post, &users, thread_author_id))
        .collect();

    let current_page = page_proto.current_page.max(0) as u32;
    Ok(ThreadDetail {
        thread,
        forum,
        page: PostsPageInfo {
            page_size: page_proto.page_size.max(0) as u32,
            current_page,
            total_page: page_proto.total_page.max(0) as u32,
            has_more: page_proto.has_more != 0,
            has_prev: page_proto.has_prev != 0,
        },
        posts,
    })
}

/// 把单个楼层 proto 归一化（对照 aiotieba `Post.from_proto`）。
fn build_post(post: &tb::Post, users: &HashMap<i64, UserCard>, thread_author_id: i64) -> Post {
    let contents = build_fragments(&post.content);
    let sign = signature_text(post);
    let text = if sign.is_empty() {
        fragments_text(&contents)
    } else {
        format!("{}\n{sign}", fragments_text(&contents))
    };

    let comments = post
        .sub_post_list
        .as_ref()
        .map_or(&[][..], |sub| sub.sub_post_list.as_slice())
        .iter()
        .map(|sub| {
            let raw = parse_sub_post(sub);
            let author = users.get(&raw.author_id).cloned().unwrap_or_default();
            finish_comment(raw, author, thread_author_id, i64::from(post.floor))
        })
        .collect();

    Post {
        id: post.id,
        floor: i64::from(post.floor),
        author: users.get(&post.author_id).cloned().unwrap_or_default(),
        author_id: post.author_id,
        contents,
        text,
        sign,
        agree: post.agree.as_ref().map_or(0, |agree| agree.agree_num),
        has_agree: post
            .agree
            .as_ref()
            .is_some_and(|agree| agree.has_agree == 1),
        disagree: post.agree.as_ref().map_or(0, |agree| agree.disagree_num),
        reply_num: i64::from(post.sub_post_number),
        create_time: i64::from(post.time),
        is_thread_author: thread_author_id == post.author_id,
        comments,
    }
}

/// 首楼正文的碎片列表（对照 aiotieba `Contents_pt`）：
/// 文本类碎片里首个 @ 是作者自我提及需整条丢弃；图片来自 `media` 字段；
/// 视频 / 语音取自独立字段。
fn build_thread_fragments(origin: &tb::thread_info::OriginThreadInfo) -> Vec<ContentFragment> {
    let mut fragments = build_fragments(&origin.content);

    // 有 @ 碎片时丢弃首个碎片（即那个 @ 作者，对照 `if ats: del ats[0]; del objs[0]`）
    if fragments
        .iter()
        .any(|fragment| matches!(fragment, ContentFragment::At { .. }))
    {
        fragments.remove(0);
    }

    // media 里的图片：720 / 960 / 原图依次取最合适的字段，缺字段时从 hash 重建
    for media in &origin.media {
        let hash = [
            media.small_pic.as_str(),
            media.big_pic.as_str(),
            media.src_pic.as_str(),
            media.origin_pic.as_str(),
        ]
        .into_iter()
        .map(image_hash)
        .find(|h| !h.is_empty())
        .unwrap_or_default();
        let url_origin = [
            media.origin_pic.as_str(),
            media.src_pic.as_str(),
            media.big_pic.as_str(),
            media.small_pic.as_str(),
        ]
        .into_iter()
        .find(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if hash.is_empty() {
                String::new()
            } else {
                hash_url(&hash, 0)
            }
        });
        let url960 = if !media.src_pic.is_empty() {
            media.src_pic.clone()
        } else if !hash.is_empty() {
            hash_url(&hash, 960)
        } else {
            url_origin.clone()
        };
        let url720 = if !media.small_pic.is_empty() {
            media.small_pic.clone()
        } else if !media.big_pic.is_empty() {
            media.big_pic.clone()
        } else {
            url960.clone()
        };
        fragments.push(ContentFragment::Image {
            url720,
            url960,
            url_origin,
            origin_size: u64::from(media.origin_size),
            show_width: media.width,
            show_height: media.height,
            hash,
        });
    }

    // 视频（width 为 0 视为没有视频，对照 FragVideo.__bool__）
    if let Some(video) = &origin.video_info
        && video.video_width != 0
    {
        fragments.push(ContentFragment::Video {
            src: video.video_url.clone(),
            cover_src: video.thumbnail_url.clone(),
            duration: video.video_duration,
            width: video.video_width,
            height: video.video_height,
            view_num: video.play_count,
        });
    }

    // 语音取第一条
    if let Some(voice) = origin.voice_info.first() {
        fragments.push(ContentFragment::Voice {
            md5: voice.voice_md5.clone(),
            duration: f64::from(voice.during_time) / 1000.0,
        });
    }

    fragments
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;
    use crate::session::test_support::fake_creds;

    fn guest() -> Session {
        Session::default()
    }

    fn data(req: &tb::PbPageReqIdl) -> &tb::pb_page_req_idl::DataReq {
        req.data.as_ref().expect("应有 data")
    }

    fn common(req: &tb::PbPageReqIdl) -> &tb::CommonReq {
        data(req).common.as_ref().expect("应有 common")
    }

    #[test]
    fn 请求字段与协议一致() {
        let req = build_request(&guest(), 881, 2, 30, PostSort::Hot, true, true, None).unwrap();
        let d = data(&req);
        assert_eq!(d.kz, 881);
        assert_eq!(d.pn, 2);
        assert_eq!(d.pid, 0);
        assert_eq!(d.rn, 30);
        assert_eq!(d.r, 2);
        assert_eq!(d.lz, 1);
        // with_comments 时附带楼中楼预览参数
        assert_eq!(d.with_floor, 1);
        assert_eq!(d.floor_sort_type, 1);
        assert_eq!(d.floor_rn, 4);
        // get_posts 必须用旧版本号
        assert_eq!(common(&req).client_version, LEGACY_VERSION);
        assert_eq!(common(&req).client_type, CLIENT_TYPE_ANDROID);
        assert!(common(&req).bduss.is_empty());
    }

    #[test]
    fn 不带楼中楼时不写预览字段() {
        let req = build_request(&guest(), 881, 1, 10, PostSort::Asc, false, false, None).unwrap();
        let d = data(&req);
        assert_eq!(d.with_floor, 0);
        assert_eq!(d.floor_rn, 4); // 字段保留默认值但服务端不展开楼中楼
        assert_eq!(d.r, 0);
        assert_eq!(d.lz, 0);

        // 登录态的 BDUSS 经 common_req 进入请求
        let logged = Session {
            creds: Some(fake_creds()),
            ..Session::default()
        };
        assert_eq!(
            common(&build_request(&logged, 881, 1, 10, PostSort::Asc, false, true, None).unwrap())
                .bduss,
            "FAKE_BDUSS_FOR_TEST"
        );
    }

    #[test]
    fn 按楼层定位时页码传0() {
        // 对照 Oolong ThreadCursor.Anchor：带 pid 定位时页码是 0，其余字段照常
        let req = build_request(
            &guest(),
            881,
            1,
            30,
            PostSort::Asc,
            false,
            true,
            Some(1_530_000_000_000),
        )
        .unwrap();
        let d = data(&req);
        assert_eq!(d.kz, 881);
        assert_eq!(d.pn, 0);
        assert_eq!(d.pid, 1_530_000_000_000);
        assert_eq!(d.rn, 30);
        assert_eq!(d.with_floor, 1);
        // Some(0) 等同于不定位
        let plain_req =
            build_request(&guest(), 881, 3, 30, PostSort::Asc, false, true, Some(0)).unwrap();
        let plain = data(&plain_req);
        assert_eq!(plain.pn, 3);
        assert_eq!(plain.pid, 0);
        assert!(matches!(
            build_request(&guest(), 881, 1, 30, PostSort::Asc, false, true, Some(-5)),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 页大小与页码越界被拒绝() {
        for bad_size in [0, 1, 31, u32::MAX] {
            assert!(matches!(
                build_request(
                    &guest(),
                    881,
                    1,
                    bad_size,
                    PostSort::Asc,
                    false,
                    false,
                    None
                ),
                Err(TiebaError::InvalidInput(_))
            ));
        }
        for bad_page in [0, u32::MAX] {
            assert!(matches!(
                build_request(
                    &guest(),
                    881,
                    bad_page,
                    10,
                    PostSort::Asc,
                    false,
                    false,
                    None
                ),
                Err(TiebaError::InvalidInput(_))
            ));
        }
    }

    fn res_with(data: Option<tb::pb_page_res_idl::DataRes>) -> tb::PbPageResIdl {
        tb::PbPageResIdl { error: None, data }
    }

    fn user(id: i64, name: &str, name_show: &str) -> tb::User {
        tb::User {
            id,
            name: name.to_owned(),
            name_show: name_show.to_owned(),
            ip_address: "山东".to_owned(),
            level_id: 9,
            ..tb::User::default()
        }
    }

    /// 一条带「回复 @x :」前缀楼中楼的楼层。
    fn post_with_comment() -> tb::Post {
        tb::Post {
            id: 1000,
            floor: 2,
            time: 1700000001,
            author_id: 7,
            sub_post_number: 12,
            agree: Some(tb::Agree {
                agree_num: 5,
                disagree_num: 0,
                ..tb::Agree::default()
            }),
            content: vec![
                tb::PbContent {
                    r#type: 0,
                    text: "正文".to_owned(),
                    ..Default::default()
                },
                tb::PbContent {
                    r#type: 2,
                    text: "shade".to_owned(),
                    c: "滑稽".to_owned(),
                    ..Default::default()
                },
            ],
            signature: Some(tb::post::SignatureData {
                content: vec![tb::post::signature_data::SignatureContent {
                    r#type: 0,
                    text: "小尾巴".to_owned(),
                }],
            }),
            sub_post_list: Some(tb::post::SubPost {
                sub_post_list: vec![tb::SubPostList {
                    id: 2000,
                    author_id: 8,
                    time: 1700000002,
                    content: vec![
                        tb::PbContent {
                            r#type: 0,
                            text: "回复 ".to_owned(),
                            ..Default::default()
                        },
                        tb::PbContent {
                            r#type: 4,
                            text: "@乙".to_owned(),
                            uid: 8,
                            ..Default::default()
                        },
                        tb::PbContent {
                            r#type: 0,
                            text: " :好的".to_owned(),
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                }],
            }),
            ..tb::Post::default()
        }
    }

    fn data_res() -> tb::pb_page_res_idl::DataRes {
        tb::pb_page_res_idl::DataRes {
            forum: Some(tb::SimpleForum {
                id: 3056531,
                name: "csgo".to_owned(),
                member_num: 660,
                post_num: 880,
                ..Default::default()
            }),
            page: Some(tb::Page {
                page_size: 30,
                current_page: 1,
                total_page: 4,
                has_more: 1,
                has_prev: 0,
                ..Default::default()
            }),
            thread: Some(tb::ThreadInfo {
                id: 881,
                title: "标题".to_owned(),
                author: Some(user(7, "楼主", "楼主昵称")),
                post_id: 999,
                reply_num: 40,
                share_num: 2,
                collect_num: 6,
                create_time: 1700000000,
                agree: Some(tb::Agree {
                    agree_num: 66,
                    disagree_num: 1,
                    ..tb::Agree::default()
                }),
                is_share_thread: 0,
                origin_thread_info: Some(tb::thread_info::OriginThreadInfo {
                    content: vec![
                        tb::PbContent {
                            r#type: 4,
                            text: "@楼主".to_owned(),
                            uid: 7,
                            ..Default::default()
                        },
                        tb::PbContent {
                            r#type: 0,
                            text: "首楼正文".to_owned(),
                            ..Default::default()
                        },
                    ],
                    media: vec![tb::Media {
                        small_pic: "http://imgsrc.baidu.com/forum/w%3D720;q=60/sign=__/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.jpg".to_owned(),
                        big_pic: "https://imgsrc.baidu.com/forum/pic/item/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.jpg".to_owned(),
                        width: 540,
                        height: 960,
                        origin_size: 2048,
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
                ..Default::default()
            }),
            post_list: vec![
                post_with_comment(),
                // AI 聊天楼层应被过滤
                tb::Post {
                    id: 1001,
                    chat_content: Some(tb::post::ChatContent {
                        bot_uk: "bot".to_owned(),
                    }),
                    ..tb::Post::default()
                },
            ],
            user_list: vec![user(7, "旧用户名", "楼主昵称"), user(8, "乙", "乙昵称")],
            thread_freq_num: 1234,
        }
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::PbPageResIdl {
            error: Some(tb::Error {
                errorno: 4,
                errmsg: "帖子不存在".to_owned(),
            }),
            data: None,
        };
        match parse_thread_detail(res) {
            Err(TiebaError::Api { code: 4, message }) => assert_eq!(message, "帖子不存在"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_thread_detail(res_with(None)),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 帖子详情解析() {
        let detail = parse_thread_detail(res_with(Some(data_res()))).unwrap();
        assert_eq!(detail.forum.id, 3056531);
        assert_eq!(detail.forum.name, "csgo");

        let thread = &detail.thread;
        assert_eq!(thread.id, 881);
        assert_eq!(thread.title, "标题");
        assert_eq!(thread.author_id, 7);
        assert_eq!(thread.author.show_name(), "楼主昵称");
        assert_eq!(thread.first_post_id, 999);
        assert_eq!(thread.view_num, 1234);
        assert_eq!(thread.reply_num, 40);
        assert_eq!(thread.agree, 66);
        assert_eq!(thread.collect_num, 6);
        assert!(!thread.is_share);

        assert!(detail.page.has_more);
        assert!(!detail.page.has_prev);
        assert_eq!(detail.page.total_page, 4);

        // AI 聊天楼层被过滤
        assert_eq!(detail.posts.len(), 1);
        let post = &detail.posts[0];
        assert_eq!(post.id, 1000);
        assert_eq!(post.floor, 2);
        assert_eq!(post.author_id, 7);
        assert_eq!(post.author.user_id, 7);
        assert!(post.is_thread_author);
        assert_eq!(post.text, "正文\n小尾巴");
        assert_eq!(post.reply_num, 12);
        assert_eq!(post.agree, 5);

        // 楼中楼预览：前缀拆掉、作者取自 user_list
        assert_eq!(post.comments.len(), 1);
        let comment = &post.comments[0];
        assert_eq!(comment.reply_to_user_id, 8);
        assert_eq!(comment.text, "好的");
        assert_eq!(comment.author.show_name(), "乙昵称");
        assert!(!comment.is_thread_author);
    }

    #[test]
    fn 首楼碎片丢弃首个at并带图片() {
        let fragments = build_thread_fragments(
            &data_res()
                .thread
                .expect("应有 thread")
                .origin_thread_info
                .expect("应有 origin"),
        );
        // 首个 @ 被丢弃，剩正文文本 + media 图片
        assert_eq!(fragments.len(), 2);
        assert!(matches!(
            &fragments[0],
            ContentFragment::Text { text } if text == "首楼正文"
        ));
        let ContentFragment::Image {
            url720,
            url960,
            url_origin,
            show_width,
            show_height,
            hash,
            ..
        } = &fragments[1]
        else {
            panic!("应为 image 碎片");
        };
        assert!(url720.contains("w%3D720"));
        assert!(url960.starts_with("https://imgsrc.baidu.com/forum/w=960"));
        assert!(url_origin.ends_with("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.jpg"));
        assert_eq!(*show_width, 540);
        assert_eq!(*show_height, 960);
        assert_eq!(hash, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    }

    #[test]
    fn 无at的首楼不删碎片() {
        let origin = tb::thread_info::OriginThreadInfo {
            content: vec![tb::PbContent {
                r#type: 0,
                text: "没有@".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let fragments = build_thread_fragments(&origin);
        assert_eq!(fragments.len(), 1);
        assert!(matches!(
            &fragments[0],
            ContentFragment::Text { text } if text == "没有@"
        ));
    }

    #[test]
    fn 分享帖首楼内容留空() {
        let mut res = data_res();
        res.thread.as_mut().unwrap().is_share_thread = 1;
        let detail = parse_thread_detail(res_with(Some(res))).unwrap();
        assert!(detail.thread.is_share);
        assert!(detail.thread.contents.is_empty());
    }

    #[test]
    fn 用户缺失时作者为默认值() {
        let mut res = data_res();
        res.user_list.clear();
        let detail = parse_thread_detail(res_with(Some(res))).unwrap();
        assert_eq!(detail.posts[0].author.user_id, 0);
    }
}
