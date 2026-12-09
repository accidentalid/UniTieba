//! 热榜接口：帖子热榜（`c/f/material/threadbang`）与吧热榜（`c/f/material/forumbang`），
//! hybrid/pc 通道（GET，JSON 响应，游客可读）。
//!
//! 请求参数与响应结构对照 Oolong `explore/HotLists.kt` 的 `HotListService`、
//! `threadRanking()` / `forumRanking()`（GPL-3.0）；referer 也照搬同一文件。
//! 取首个条目非空的榜（对照 Oolong 的 `tabs.firstOrNull { … isNotEmpty() }`）。

use serde::Serialize;
use serde_json::Value;

use super::{FeedForum, FeedPage, FeedPagination, FeedThread, FeedUser};
use crate::error::TiebaError;
use crate::http::{ApiClient, HybridMethod};
use crate::session::Session;

/// 帖子热榜路径。
const THREAD_BANG_PATH: &str = "/c/f/material/threadbang";

/// 吧热榜路径。
const FORUM_BANG_PATH: &str = "/c/f/material/forumbang";

/// 照搬 Oolong HotLists.kt 的请求 referer。
const BANG_REFERER: &str = "https://tieba.baidu.com/mo/q/hybrid-usergrow-base/informativeTab";

/// 吧热榜的一条。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BangForum {
    /// 吧 id（fid）。
    pub id: i64,
    /// 吧名。
    pub name: String,
    /// 吧头像 URL。
    pub avatar: String,
    /// 关注数。
    pub members: i64,
    /// 上榜理由（如「昨日新增关注 xxx」）。
    pub score: String,
}

/// 从 JSON 对象读字符串字段。
fn str_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// 从 JSON 对象读整数段。
fn int_field(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// 取 `data.tab_list` 里第一个 `list_key` 非空的榜。
fn first_tab<'a>(value: &'a Value, list_key: &str) -> Option<&'a Value> {
    value
        .pointer("/data/tab_list")
        .and_then(Value::as_array)?
        .iter()
        .find(|tab| {
            tab.get(list_key)
                .and_then(Value::as_array)
                .is_some_and(|list| !list.is_empty())
        })
}

/// 把一个榜里的帖子 JSON 数组归一化为信息流卡片（纯函数）。
/// 字段取法对照 Oolong `WebThread`（与客户端列表共用一套 JSON 字段）。
fn parse_threads(threads: &[Value]) -> Vec<FeedThread> {
    threads
        .iter()
        .map(|thread| {
            let author = thread.get("author");
            let forum = thread.get("forum_info");
            let no_title = int_field(thread, "is_ntitle") == 1;
            let mut summary = thread
                .get("rich_abstract")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|piece| piece.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            if summary.is_empty() {
                summary = thread
                    .get("first_post_content")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .filter_map(|piece| piece.get("text").and_then(Value::as_str))
                            .collect::<Vec<_>>()
                            .join("")
                    })
                    .unwrap_or_default();
            }
            FeedThread {
                id: if int_field(thread, "id") != 0 {
                    int_field(thread, "id")
                } else {
                    int_field(thread, "tid")
                },
                // is_ntitle 为 1 时 title 是首楼文本的复制品，不当标题
                title: if no_title {
                    String::new()
                } else {
                    str_field(thread, "title")
                },
                summary,
                thumbnails: thread
                    .get("media")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .filter_map(|media| {
                                let src = str_field(media, "src_pic");
                                if !src.is_empty() {
                                    Some(src)
                                } else {
                                    let big = str_field(media, "big_pic");
                                    if !big.is_empty() {
                                        Some(big)
                                    } else {
                                        let origin = str_field(media, "origin_pic");
                                        if origin.is_empty() {
                                            None
                                        } else {
                                            Some(origin)
                                        }
                                    }
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                origin_thumbnails: thread
                    .get("media")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .filter_map(|media| {
                                ["origin_pic", "src_pic", "big_pic", "small_pic"]
                                    .into_iter()
                                    .map(|k| str_field(media, k))
                                    .find(|s| !s.is_empty())
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                forum: FeedForum {
                    id: forum
                        .map_or(0, |f| int_field(f, "id"))
                        .max(int_field(thread, "fid")),
                    name: forum
                        .map_or_else(|| str_field(thread, "fname"), |f| str_field(f, "name")),
                    avatar: forum.map_or_else(String::new, |f| str_field(f, "avatar")),
                },
                author: FeedUser {
                    id: author
                        .map_or_else(|| int_field(thread, "author_id"), |u| int_field(u, "id")),
                    name: author
                        .map(|u| {
                            let name_show = str_field(u, "name_show");
                            if name_show.is_empty() {
                                str_field(u, "name")
                            } else {
                                name_show
                            }
                        })
                        .unwrap_or_default(),
                    avatar: author.map(|u| str_field(u, "portrait")).unwrap_or_default(),
                },
                reply_num: int_field(thread, "reply_num") as i32,
                // 帖子热榜的 JSON 不带浏览数字段（Oolong 的 WebThread 同样没有）
                view_num: 0,
                agree_num: int_field(thread, "agree_num"),
                last_reply_time: int_field(thread, "last_time_int"),
                is_top: int_field(thread, "is_top") != 0,
                is_good: int_field(thread, "is_good") != 0,
            }
        })
        .collect()
}

/// 把一个榜里的吧 JSON 数组归一化（纯函数）。
fn parse_forums(forums: &[Value]) -> Vec<BangForum> {
    forums
        .iter()
        .map(|forum| BangForum {
            id: int_field(forum, "forum_id"),
            name: str_field(forum, "forum_name"),
            avatar: str_field(forum, "avatar"),
            members: int_field(forum, "member_count"),
            score: str_field(forum, "score_desc"),
        })
        .collect()
}

/// 校验 tab_code 参数（纯函数）。
fn validate_tab_code(tab_code: &str) -> Result<(), TiebaError> {
    if tab_code.is_empty() {
        return Err(TiebaError::InvalidInput("tab_code 不能为空".to_owned()));
    }
    Ok(())
}

/// 请求热榜并取首个条目非空的榜（纯参数构造 + 网络调用）。
async fn fetch_bang(client: &ApiClient, path: &str, tab_code: &str) -> Result<Value, TiebaError> {
    validate_tab_code(tab_code)?;
    let params = vec![
        ("tab_code".to_owned(), tab_code.to_owned()),
        ("is_need_tab".to_owned(), "0".to_owned()),
    ];
    // 公开榜单不带凭据；签名与公共参数由 hybrid 通道补齐
    client
        .hybrid(path, &params, HybridMethod::Get, None, Some(BANG_REFERER))
        .await
}

/// 拉取帖子热榜（按 `tab_code` 排序，如 `thread_uv_num` 昨日最多浏览、
/// `thread_reply_num` 最多回复）。
pub async fn get_thread_bang(
    client: &ApiClient,
    _session: &Session,
    tab_code: &str,
) -> Result<FeedPage, TiebaError> {
    let value = fetch_bang(client, THREAD_BANG_PATH, tab_code).await?;
    let threads = first_tab(&value, "thread_list")
        .and_then(|tab| tab.get("thread_list"))
        .and_then(Value::as_array)
        .map(|list| parse_threads(list))
        .unwrap_or_default();
    // 榜单是单页的
    Ok(FeedPage {
        page: FeedPagination {
            has_more: false,
            page_tag: String::new(),
            request_unix: 0,
        },
        items: threads,
    })
}

/// 拉取吧热榜（按 `tab_code` 排序，如 `forum_like_num` 昨日最多关注）。
pub async fn get_forum_bang(
    client: &ApiClient,
    _session: &Session,
    tab_code: &str,
) -> Result<Vec<BangForum>, TiebaError> {
    let value = fetch_bang(client, FORUM_BANG_PATH, tab_code).await?;
    let forums = first_tab(&value, "forum_list")
        .and_then(|tab| tab.get("forum_list"))
        .and_then(Value::as_array)
        .map(|list| parse_forums(list))
        .unwrap_or_default();
    Ok(forums)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 帖子热榜json归一为卡片() {
        let value = json!({
            "data": {
                "tab_list": [
                    { "thread_list": [] },
                    {
                        "name": "昨日最多浏览",
                        "thread_list": [
                            {
                                "id": 910_005,
                                "title": "热榜帖",
                                "is_ntitle": 0,
                                "author": { "id": 7, "name": "old", "name_show": "昵称", "portrait": "p.jpg" },
                                "fid": 3056531,
                                "fname": "csgo",
                                "forum_info": { "id": 3056531, "name": "csgo", "avatar": "f.jpg" },
                                "last_time_int": 1_700_000_300,
                                "rich_abstract": [ { "text": "摘要" } ],
                                "media": [ { "src_pic": "s.jpg" }, { "big_pic": "b.jpg" } ],
                                "reply_num": 21,
                                "agree_num": 140,
                                "is_good": 1,
                                "is_top": 0
                            }
                        ]
                    }
                ]
            }
        });
        let tab = first_tab(&value, "thread_list").expect("应取到非空榜");
        let threads = parse_threads(tab.get("thread_list").and_then(Value::as_array).unwrap());
        assert_eq!(threads.len(), 1);
        let card = &threads[0];
        assert_eq!(card.id, 910_005);
        assert_eq!(card.title, "热榜帖");
        assert_eq!(card.summary, "摘要");
        assert_eq!(
            card.thumbnails,
            vec!["s.jpg".to_owned(), "b.jpg".to_owned()]
        );
        assert_eq!(card.forum.name, "csgo");
        assert_eq!(card.forum.avatar, "f.jpg");
        assert_eq!(card.author.name, "昵称");
        assert_eq!(card.reply_num, 21);
        assert_eq!(card.agree_num, 140);
        assert!(card.is_good);
        assert!(!card.is_top);
    }

    #[test]
    fn is_ntitle时标题留空且无摘要时用首楼() {
        let threads = parse_threads(&[json!({
            "tid": 42,
            "title": "首楼文本复制",
            "is_ntitle": 1,
            "author_id": 3,
            "fid": 1,
            "fname": "吧名",
            "first_post_content": [ { "text": "首楼文本" } ]
        })]);
        let card = &threads[0];
        assert_eq!(card.title, "");
        assert_eq!(card.summary, "首楼文本");
        assert_eq!(card.id, 42);
        assert_eq!(card.author.id, 3);
        assert_eq!(card.forum.name, "吧名");
    }

    #[test]
    fn 吧热榜json归一() {
        let value = json!({
            "data": {
                "tab_list": [
                    {
                        "name": "昨日最多关注",
                        "forum_list": [
                            {
                                "forum_id": 3056531,
                                "forum_name": "csgo",
                                "avatar": "a.jpg",
                                "member_count": 4_000_000,
                                "score_desc": "新增关注 1200"
                            }
                        ]
                    }
                ]
            }
        });
        let tab = first_tab(&value, "forum_list").expect("应取到非空榜");
        let forums = parse_forums(tab.get("forum_list").and_then(Value::as_array).unwrap());
        assert_eq!(forums.len(), 1);
        assert_eq!(forums[0].id, 3056531);
        assert_eq!(forums[0].name, "csgo");
        assert_eq!(forums[0].members, 4_000_000);
        assert_eq!(forums[0].score, "新增关注 1200");
    }

    #[test]
    fn 无非空榜时为空列表() {
        let value = json!({ "data": { "tab_list": [ { "thread_list": [] } ] } });
        assert!(first_tab(&value, "thread_list").is_none());
    }

    #[test]
    fn tab_code为空被拒绝() {
        assert!(validate_tab_code("").is_err());
        assert!(validate_tab_code("thread_uv_num").is_ok());
    }
}
