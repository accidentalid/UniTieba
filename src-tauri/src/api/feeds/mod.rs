//! 首页信息流接口：推荐流（personalized）、热门流（hotThreadList）、关注流（userlike），
//! 以及话题榜（topicList）与热榜（threadbang / forumbang）。
//!
//! 请求字段与解析逻辑移植自 Oolong（GPL-3.0），各文件头注明出处：
//! - `personalized.rs` 对照 `explore/ExploreRemoteDataSource.kt` 的 `personalized()`
//! - `hot.rs` 对照同文件的 `hotThreads()`
//! - `userlike.rs` 对照同文件的 `userLike()`
//! - `topic_list.rs` 对照同文件的 `topics()`
//! - `bang.rs` 对照 `explore/HotLists.kt`
//! - 推广卡识别参考 Oolong `data/explore/ExploreRepository.kt` 的 `filter`（GPL-3.0）
//!
//! 用到的 proto 取自 Oolong `core/network/src/main/proto/`，适配方式与来源登记见
//! `src-tauri/proto/NOTICE.md`；`ThreadInfo` 等共用消息沿用仓库已有的 aiotieba 版本。

pub mod bang;
pub mod hot;
pub mod personalized;
pub mod topic_list;
pub mod userlike;

use serde::Serialize;

use crate::api::thread_detail::content::{build_fragments, fragments_text};
use crate::proto::tb;

/// 信息流分页信息（各接口返回形式不一，统一归一）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedPagination {
    /// 是否还有下一页。
    pub has_more: bool,
    /// 下一页游标（仅关注流返回 pageTag，其余接口为空串）。
    pub page_tag: String,
    /// 关注流返回的本次请求时间戳（Unix 秒），其余接口为 0。
    pub request_unix: i64,
}

/// 信息流帖子所在的吧。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedForum {
    /// 吧 id（fid）。
    pub id: i64,
    /// 吧名。
    pub name: String,
    /// 吧头像 URL。
    pub avatar: String,
}

/// 信息流帖子的作者。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedUser {
    /// 用户 id。
    pub id: i64,
    /// 展示名：昵称优先，没有昵称时用用户名。
    pub name: String,
    /// 头像 URL（portrait）。
    pub avatar: String,
}

/// 信息流帖子卡片。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedThread {
    /// 帖子 id（tid）。
    pub id: i64,
    /// 标题（视频/图片流等帖子没有标题，为空时前端以摘要兜底）。
    pub title: String,
    /// 摘要：首楼文本。
    pub summary: String,
    /// 缩略图 URL（列表卡片用）。
    pub thumbnails: Vec<String>,
    /// 高清/原图预览 URL（大图看图器 / 悬停预览用，与 `thumbnails` 按下标对应）。
    pub origin_thumbnails: Vec<String>,
    /// 所在吧。
    pub forum: FeedForum,
    /// 作者。
    pub author: FeedUser,
    /// 回复数。
    pub reply_num: i32,
    /// 浏览数。
    pub view_num: i32,
    /// 点赞数。
    pub agree_num: i64,
    /// 最后回复时间（Unix 秒）。
    pub last_reply_time: i64,
    /// 是否置顶。
    pub is_top: bool,
    /// 是否精华。
    pub is_good: bool,
}

/// 信息流页。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedPage {
    /// 分页信息。
    pub page: FeedPagination,
    /// 本页帖子。
    pub items: Vec<FeedThread>,
}

/// 归一化后会丢失这几项标志。79 是商品推广，80 是预约推广。
/// 直播卡使用独立的 ala_info，普通视频和图文直播帖不据此过滤。
fn is_promotion(thread: &tb::ThreadInfo) -> bool {
    thread.is_ad != 0
        || matches!(thread.thread_type, 79 | 80)
        || thread.ala_info.is_some()
        || !thread.game_card.trim().is_empty()
}

/// 把 proto 的 `ThreadInfo` 归一化为信息流卡片。
/// 字段取法对照 Oolong `ThreadSummaryMapping.kt` 的 `toOwnThreadSummary()`（GPL-3.0）；
/// `media`、`forum_info` 等字段已按 Oolong 的 `ThreadInfo.proto` 补进仓库的 proto。
fn feed_thread_from_pb(thread: &tb::ThreadInfo) -> FeedThread {
    let author = thread.author.as_ref();
    let forum = thread.forum_info.as_ref();
    FeedThread {
        // 信息流里 thread_id 才是帖子 id（多数时候与 id 相同）
        id: if thread.thread_id != 0 {
            thread.thread_id
        } else {
            thread.id
        },
        // 视频 / 图片流这类无标题帖按 Oolong 的做法清空标题，由前端用摘要兜底
        title: if thread.is_no_title == 1 {
            String::new()
        } else {
            thread.title.clone()
        },
        summary: summary_of(thread),
        thumbnails: thumbnails_of(thread),
        origin_thumbnails: origin_thumbnails_of(thread),
        forum: FeedForum {
            id: forum.map_or(thread.fid, |forum| {
                if forum.id != 0 { forum.id } else { thread.fid }
            }),
            name: match (&thread.fname, forum) {
                (name, _) if !name.is_empty() => name.clone(),
                (_, Some(forum)) => forum.name.clone(),
                (name, None) => name.clone(),
            },
            avatar: forum.map_or_else(String::new, |forum| forum.avatar.clone()),
        },
        author: FeedUser {
            id: author.map_or(thread.author_id, |user| user.id),
            name: author.map_or_else(String::new, display_name),
            avatar: author.map_or_else(String::new, |user| user.portrait.clone()),
        },
        reply_num: thread.reply_num,
        view_num: thread.view_num,
        // 点赞数优先取 agree 消息里的计数，没有该消息时退回 agree_num 字段
        agree_num: thread
            .agree
            .as_ref()
            .map_or(i64::from(thread.agree_num), |agree| agree.agree_num),
        last_reply_time: i64::from(thread.last_time_int),
        is_top: thread.is_top != 0,
        is_good: thread.is_good != 0,
    }
}

/// 帖子卡片的缩略图与高清预览图：图片帖取 `media`；没有图片（视频帖）时用视频封面兜底。
fn collect_media_urls(thread: &tb::ThreadInfo, pick: fn(&tb::Media) -> String) -> Vec<String> {
    let mut urls: Vec<String> = thread
        .media
        .iter()
        .map(pick)
        .filter(|url| !url.is_empty())
        .collect();
    if urls.is_empty()
        && let Some(video) = thread.video_info.as_ref()
        && !video.thumbnail_url.is_empty()
    {
        urls.push(video.thumbnail_url.clone());
    }
    urls
}

/// 帖子卡片的缩略图（列表网格用）。信息流与吧内帖子列表共用。
pub(crate) fn thumbnails_of(thread: &tb::ThreadInfo) -> Vec<String> {
    collect_media_urls(thread, pick_thumbnail)
}

/// 帖子卡片的高清/原图地址（大图看图器 / 悬停预览用）。
pub(crate) fn origin_thumbnails_of(thread: &tb::ThreadInfo) -> Vec<String> {
    collect_media_urls(thread, pick_origin_thumbnail)
}

fn first_non_empty(candidates: &[&str]) -> String {
    candidates
        .iter()
        .copied()
        .find(|s| !s.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// 列表卡片缩略图地址：优先高清预览（src_pic），再取中大图 / 原图 / 小图。
fn pick_thumbnail(media: &tb::Media) -> String {
    first_non_empty(&[
        &media.src_pic,
        &media.big_pic,
        &media.origin_pic,
        &media.small_pic,
    ])
}

/// 大图浏览 / 悬停预览地址：优先原图（origin_pic），其次 1920 高清图（src_pic），再其次大图/小图。
fn pick_origin_thumbnail(media: &tb::Media) -> String {
    first_non_empty(&[
        &media.origin_pic,
        &media.src_pic,
        &media.big_pic,
        &media.small_pic,
    ])
}

/// 用户展示名：昵称优先，没有昵称时用用户名。
fn display_name(user: &tb::User) -> String {
    if user.name_show.is_empty() {
        user.name.clone()
    } else {
        user.name_show.clone()
    }
}

/// 帖子卡片的摘要：首楼文本（帖子没有标题时它就是标题的兜底）；
/// 响应里没有首楼内容时退回 `rich_abstract`（Oolong 的吧内列表取的就是它）。
/// 两种都复用帖子内容解析：表情、图片等非文本碎片不计入，避免摘要里混进 `image_emoticon…` 代码。
pub(crate) fn summary_of(thread: &tb::ThreadInfo) -> String {
    if !thread.first_post_content.is_empty() {
        return fragments_text(&build_fragments(&thread.first_post_content));
    }
    fragments_text(&build_fragments(&thread.rich_abstract))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author(id: i64, name: &str, name_show: &str, portrait: &str) -> tb::User {
        tb::User {
            id,
            name: name.to_owned(),
            name_show: name_show.to_owned(),
            portrait: portrait.to_owned(),
            ..tb::User::default()
        }
    }

    fn thread() -> tb::ThreadInfo {
        tb::ThreadInfo {
            id: 910_001,
            title: "信息流标题".to_owned(),
            fid: 3056531,
            fname: "csgo".to_owned(),
            author_id: 7,
            author: Some(author(7, "oldname", "昵称", "portrait.jpg")),
            reply_num: 12,
            view_num: 345,
            agree: Some(tb::Agree {
                agree_num: 42,
                ..tb::Agree::default()
            }),
            last_time_int: 1_700_000_100,
            is_top: 1,
            is_good: 0,
            first_post_content: vec![
                tb::PbContent {
                    text: "首楼前半".to_owned(),
                    ..tb::PbContent::default()
                },
                tb::PbContent {
                    text: "首楼后半".to_owned(),
                    ..tb::PbContent::default()
                },
            ],
            ..tb::ThreadInfo::default()
        }
    }

    #[test]
    fn thread_info字段按取法归一() {
        let card = feed_thread_from_pb(&thread());
        assert_eq!(card.id, 910_001);
        assert_eq!(card.title, "信息流标题");
        assert_eq!(card.summary, "首楼前半首楼后半");
        assert_eq!(card.forum.id, 3056531);
        assert_eq!(card.forum.name, "csgo");
        // 夹具里没有 forum_info，吧头像为空
        assert_eq!(card.forum.avatar, "");
        assert_eq!(card.author.id, 7);
        assert_eq!(card.author.name, "昵称");
        assert_eq!(card.author.avatar, "portrait.jpg");
        assert_eq!(card.reply_num, 12);
        assert_eq!(card.view_num, 345);
        assert_eq!(card.agree_num, 42);
        assert_eq!(card.last_reply_time, 1_700_000_100);
        assert!(card.is_top);
        assert!(!card.is_good);
        assert!(card.thumbnails.is_empty());
    }

    #[test]
    fn 无author时用author_id兜底() {
        let mut t = thread();
        t.author = None;
        let card = feed_thread_from_pb(&t);
        assert_eq!(card.author.id, 7);
        assert_eq!(card.author.name, "");
        assert_eq!(card.author.avatar, "");
    }

    #[test]
    fn 视频帖封面进缩略图() {
        let mut t = thread();
        t.video_info = Some(tb::VideoInfo {
            thumbnail_url: "cover.jpg".to_owned(),
            ..tb::VideoInfo::default()
        });
        let card = feed_thread_from_pb(&t);
        assert_eq!(card.thumbnails, vec!["cover.jpg".to_owned()]);
    }

    #[test]
    fn 无标题时标题留空由前端兜底() {
        let mut t = thread();
        t.title = String::new();
        let card = feed_thread_from_pb(&t);
        assert_eq!(card.title, "");
        assert_eq!(card.summary, "首楼前半首楼后半");
    }

    #[test]
    fn 图片帖缩略图取media无图时才用视频封面() {
        let mut t = thread();
        t.media = vec![
            tb::Media {
                origin_pic: "origin.jpg".to_owned(),
                src_pic: "src1920.jpg".to_owned(),
                big_pic: "big.jpg".to_owned(),
                small_pic: "small.jpg".to_owned(),
                ..tb::Media::default()
            },
            tb::Media {
                src_pic: "src2.jpg".to_owned(),
                small_pic: "small2.jpg".to_owned(),
                ..tb::Media::default()
            },
            tb::Media {
                small_pic: "small3.jpg".to_owned(),
                ..tb::Media::default()
            },
            tb::Media::default(),
        ];
        t.video_info = Some(tb::VideoInfo {
            thumbnail_url: "cover.jpg".to_owned(),
            ..tb::VideoInfo::default()
        });
        let card = feed_thread_from_pb(&t);
        // 卡片优先 src_pic（没有再回退 big/origin/small）；看图器预览优先原图 / src_pic
        assert_eq!(
            card.thumbnails,
            vec![
                "src1920.jpg".to_owned(),
                "src2.jpg".to_owned(),
                "small3.jpg".to_owned()
            ]
        );
        assert_eq!(
            card.origin_thumbnails,
            vec![
                "origin.jpg".to_owned(),
                "src2.jpg".to_owned(),
                "small3.jpg".to_owned()
            ]
        );
    }

    #[test]
    fn 吧信息优先取forum_info() {
        let mut t = thread();
        t.forum_info = Some(tb::SimpleForum {
            id: 3056531,
            name: "csgo".to_owned(),
            avatar: "forum.jpg".to_owned(),
            ..tb::SimpleForum::default()
        });
        let card = feed_thread_from_pb(&t);
        assert_eq!(card.forum.id, 3056531);
        assert_eq!(card.forum.name, "csgo");
        assert_eq!(card.forum.avatar, "forum.jpg");
    }

    #[test]
    fn thread_id非零时作为帖子id且无标题标志清空标题() {
        let mut t = thread();
        t.thread_id = 910_002;
        t.is_no_title = 1;
        let card = feed_thread_from_pb(&t);
        assert_eq!(card.id, 910_002);
        assert_eq!(card.title, "");
    }

    #[test]
    fn 没有agree消息时点赞数取agree_num字段() {
        let mut t = thread();
        t.agree = None;
        t.agree_num = 7;
        assert_eq!(feed_thread_from_pb(&t).agree_num, 7);
    }
}
