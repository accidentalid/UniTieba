//! 关注流（关注的人的帖子与回复）接口（cmd=309474，protobuf 通道）。
//!
//! 请求字段与解析对照 Oolong `explore/ExploreService.kt`、
//! `explore/ExploreRemoteDataSource.kt` 的 `userLike()`（GPL-3.0）。
//!
//! 游标翻页：首页 `page_tag` 传空串（load_type=1）、`last_request_unix` 传 0，
//! 之后带上上一页响应里的 page_tag（load_type=2）与 requestUnix。
//! 关注流必须登录态；游客态只保证返回正常业务错误。

use prost::Message;
use serde::Serialize;

use super::{FeedPagination, FeedThread, display_name, feed_thread_from_pb, is_promotion};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_userlike` 的命令号。
const CMD: u32 = 309474;

/// 接口路径。
const PATH: &str = "/c/f/concern/userlike";

/// 关注的人在一帖里的那一层（回复/发帖内容）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserLikePost {
    /// 回复 id（pid；关注的人发新帖时等于帖内首楼）。
    pub id: i64,
    /// 回复文本（首楼文本）。
    pub text: String,
    /// 回复作者 id。
    pub author_id: i64,
    /// 回复作者展示名：昵称优先，没有昵称时用用户名。
    pub author_name: String,
    /// 回复作者头像 URL。
    pub author_avatar: String,
    /// 回复时间（Unix 秒）。
    pub time: i64,
}

/// 关注流的一条：所在帖子 + 关注的人在这一帖里的那一层（如有）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserLikeItem {
    /// 所在帖子。
    pub thread: FeedThread,
    /// 关注的人在这一帖里的那一层；关注的人发新帖时服务端不带这一层（为 null），
    /// 此时按「关注的人发了帖」展示即可。
    pub post: Option<UserLikePost>,
}

/// 关注流页。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserLikePage {
    /// 分页信息（hasMore、下一页游标 pageTag、requestUnix）。
    pub page: FeedPagination,
    /// 本页条目。
    pub items: Vec<UserLikeItem>,
}

/// 构造关注流请求（纯函数）。
fn build_request(session: &Session, page_tag: &str, last_request_unix: i64) -> tb::UserLikeRequest {
    tb::UserLikeRequest {
        data: Some(tb::UserLikeRequestData {
            common: Some(session.common_req(LATEST_VERSION)),
            page_tag: page_tag.to_owned(),
            last_request_unix: last_request_unix.max(0) as u64,
            // Oolong 固定传 1（关注的人）
            follow_type: 1,
            load_type: if page_tag.is_empty() { 1 } else { 2 },
        }),
    }
}

/// 把响应归一化为关注流页（纯函数）。
///
/// 只保留 recommendType==1（关注的人自己的动态）且带帖子的条目，
/// 与 Oolong `ExploreRepository.followedThreads()` 的过滤一致；那一层（postData）可有可无——
/// 实测关注的人发新帖时服务端不带它，所以不能拿它当必要条件。
fn parse_userlike_page(res: tb::UserLikeResponse) -> Result<UserLikePage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("UserLikeResponse 缺少 data".to_owned()))?;

    let items: Vec<UserLikeItem> = data
        .thread_info
        .iter()
        .filter(|concern| concern.recommend_type == 1)
        .filter_map(|concern| {
            let thread = concern.thread_list.as_ref().filter(|t| !is_promotion(t))?;
            let post = concern.post_data.as_ref().map(|post| {
                let author = post.author.as_ref();
                UserLikePost {
                    id: post.id as i64,
                    // 回复文本：有标题用 postTitle，否则拼正文
                    text: if post.post_title.is_empty() {
                        post.content
                            .iter()
                            .map(|content| content.text.as_str())
                            .collect::<Vec<_>>()
                            .join("")
                    } else {
                        post.post_title.clone()
                    },
                    author_id: author.map_or(0, |user| user.id),
                    author_name: author.map_or_else(String::new, display_name),
                    author_avatar: author.map_or_else(String::new, |user| user.portrait.clone()),
                    time: post.time as i64,
                }
            });
            Some(UserLikeItem {
                thread: feed_thread_from_pb(thread),
                post,
            })
        })
        .collect();

    Ok(UserLikePage {
        page: FeedPagination {
            has_more: data.has_more != 0,
            page_tag: data.page_tag.clone(),
            request_unix: data.request_unix as i64,
        },
        items,
    })
}

/// 拉取一页关注流（关注的人的帖子与回复）。
///
/// 首页 `page_tag` 传空串、`last_request_unix` 传 0；之后传上一页响应的
/// `page.page_tag` 与 `page.request_unix`。需要登录态。
pub async fn get_userlike(
    client: &ApiClient,
    session: &Session,
    page_tag: &str,
    last_request_unix: i64,
) -> Result<UserLikePage, TiebaError> {
    let req = build_request(session, page_tag, last_request_unix);
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::UserLikeResponse::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("UserLikeResponse: {err}")))?;
    parse_userlike_page(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;

    fn guest() -> Session {
        Session::default()
    }

    fn data(req: &tb::UserLikeRequest) -> &tb::UserLikeRequestData {
        req.data.as_ref().expect("应有 data")
    }

    fn common(req: &tb::UserLikeRequest) -> &tb::CommonReq {
        data(req).common.as_ref().expect("应有 common")
    }

    #[test]
    fn 首页请求游标为空且load_type为1() {
        let req = build_request(&guest(), "", 0);
        let d = data(&req);
        assert_eq!(d.page_tag, "");
        assert_eq!(d.last_request_unix, 0);
        assert_eq!(d.load_type, 1);
        assert_eq!(d.follow_type, 1);
        assert_eq!(common(&req).client_version, LATEST_VERSION);
        assert_eq!(common(&req).client_type, CLIENT_TYPE_ANDROID);
        assert!(common(&req).bduss.is_empty());
    }

    #[test]
    fn 追加页带上一页游标且load_type为2() {
        let req = build_request(&guest(), "tag-42", 1_700_000_000);
        let d = data(&req);
        assert_eq!(d.page_tag, "tag-42");
        assert_eq!(d.last_request_unix, 1_700_000_000);
        assert_eq!(d.load_type, 2);
    }

    #[test]
    fn 负时间戳归一为0() {
        assert_eq!(data(&build_request(&guest(), "", -5)).last_request_unix, 0);
    }

    fn concern(
        recommend_type: i32,
        thread: Option<tb::ThreadInfo>,
        post: Option<tb::PostData>,
    ) -> tb::ConcernData {
        tb::ConcernData {
            thread_list: thread,
            post_data: post,
            recommend_type,
            source: 0,
            recommend_user_list: Vec::new(),
        }
    }

    fn post_data() -> tb::PostData {
        tb::PostData {
            id: 880_001,
            content: vec![tb::PbContent {
                text: "回复内容".to_owned(),
                ..tb::PbContent::default()
            }],
            post_title: String::new(),
            author: Some(tb::User {
                id: 7,
                name: "oldname".to_owned(),
                name_show: "昵称".to_owned(),
                portrait: "portrait.jpg".to_owned(),
                ..tb::User::default()
            }),
            time: 1_700_000_050,
        }
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::UserLikeResponse {
            error: Some(tb::Error {
                errorno: 300001,
                errmsg: "需要登录".to_owned(),
            }),
            data: None,
        };
        match parse_userlike_page(res) {
            Err(TiebaError::Api {
                code: 300001,
                message,
            }) => assert_eq!(message, "需要登录"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_userlike_page(tb::UserLikeResponse {
                error: None,
                data: None
            }),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 过滤推荐类型且缺帖子的丢弃而缺那一层的保留() {
        let thread = tb::ThreadInfo {
            id: 910_004,
            title: "被回复的帖子".to_owned(),
            fname: "csgo".to_owned(),
            fid: 3056531,
            ..tb::ThreadInfo::default()
        };
        let mut thread_without_post = tb::ThreadInfo {
            id: 910_005,
            title: "关注的人发的新帖".to_owned(),
            ..tb::ThreadInfo::default()
        };
        thread_without_post.thread_id = 910_005;
        let res = tb::UserLikeResponse {
            error: None,
            data: Some(tb::UserLikeResponseData {
                thread_info: vec![
                    concern(1, Some(thread), Some(post_data())),
                    // 即使 recommendType 是 1，也跳过显式推广卡。
                    concern(
                        1,
                        Some(tb::ThreadInfo {
                            thread_type: 80,
                            ..Default::default()
                        }),
                        None,
                    ),
                    // recommendType != 1 的丢弃（对照 Oolong 的过滤）
                    concern(2, Some(tb::ThreadInfo::default()), Some(post_data())),
                    // 缺帖子的丢弃
                    concern(1, None, Some(post_data())),
                    // 实测关注的人发新帖时服务端不带那一层：保留，post 为 None
                    concern(1, Some(thread_without_post), None),
                ],
                page_tag: "next-tag".to_owned(),
                has_more: 1,
                request_unix: 1_700_000_200,
            }),
        };
        let page = parse_userlike_page(res).unwrap();
        assert_eq!(page.items.len(), 2);
        let item = &page.items[0];
        assert_eq!(item.thread.id, 910_004);
        assert_eq!(item.thread.forum.name, "csgo");
        let post = item.post.as_ref().expect("应带那一层");
        assert_eq!(post.id, 880_001);
        assert_eq!(post.text, "回复内容");
        assert_eq!(post.author_id, 7);
        assert_eq!(post.author_name, "昵称");
        assert_eq!(post.author_avatar, "portrait.jpg");
        assert_eq!(post.time, 1_700_000_050);
        assert_eq!(page.items[1].thread.id, 910_005);
        assert!(page.items[1].post.is_none());
        // 分页字段原样带出
        assert!(page.page.has_more);
        assert_eq!(page.page.page_tag, "next-tag");
        assert_eq!(page.page.request_unix, 1_700_000_200);
    }

    #[test]
    fn 帖子回复无标题时取正文文本() {
        let mut post = post_data();
        post.content = vec![tb::PbContent {
            text: "正文内容".to_owned(),
            ..tb::PbContent::default()
        }];
        let res = tb::UserLikeResponse {
            error: None,
            data: Some(tb::UserLikeResponseData {
                thread_info: vec![concern(
                    1,
                    Some(tb::ThreadInfo {
                        id: 1,
                        first_post_content: vec![tb::PbContent {
                            text: "首楼文本兜底".to_owned(),
                            ..tb::PbContent::default()
                        }],
                        ..tb::ThreadInfo::default()
                    }),
                    Some(post),
                )],
                page_tag: String::new(),
                has_more: 0,
                request_unix: 0,
            }),
        };
        let page = parse_userlike_page(res).unwrap();
        let post = page.items[0].post.as_ref().expect("应带那一层");
        assert_eq!(post.text, "正文内容");
        assert_eq!(page.items[0].thread.summary, "首楼文本兜底");
        assert_eq!(page.items[0].thread.title, "");
        assert!(!page.page.has_more);
    }

    #[test]
    fn 帖子回复有标题时用标题() {
        let mut post = post_data();
        post.post_title = "回复标题".to_owned();
        post.content = Vec::new();
        let res = tb::UserLikeResponse {
            error: None,
            data: Some(tb::UserLikeResponseData {
                thread_info: vec![concern(
                    1,
                    Some(tb::ThreadInfo {
                        id: 1,
                        ..tb::ThreadInfo::default()
                    }),
                    Some(post),
                )],
                page_tag: String::new(),
                has_more: 0,
                request_unix: 0,
            }),
        };
        let page = parse_userlike_page(res).unwrap();
        let post = page.items[0].post.as_ref().expect("应带那一层");
        assert_eq!(post.text, "回复标题");
    }
}
