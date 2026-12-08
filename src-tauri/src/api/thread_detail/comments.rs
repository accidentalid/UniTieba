//! 楼中楼接口 `get_comments`（cmd=302002，路径 `/c/f/pb/floor`，游客可读）。
//!
//! 使用默认客户端版本号（[`crate::consts::LATEST_VERSION`]，非 LEGACY_VERSION）。
//! 请求字段与解析逻辑对照 aiotieba `api/get_comments`（The Unlicense）。
//!
//! 楼中楼正文若以「回复 @xxx :」开头，aiotieba 会把该前缀拆成 `reply_to_id`
//! 字段并把剩余内容作为正文，这里照做（见 [`split_reply_prefix`]）。

use prost::Message;
use serde::{Deserialize, Serialize};

use crate::api::thread_detail::content::{
    ContentFragment, ForumCard, UserCard, build_forum, build_fragments, build_user, fragments_text,
    signature_text,
};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_comments` 的命令号。
const CMD: u32 = 302002;

/// 接口路径。
const PATH: &str = "/c/f/pb/floor";

/// 楼中楼排序方式（取值对照 aiotieba `enums.CommentSortType`）。
///
/// 传给前端时序列化为 `"asc"` / `"desc"` / `"hot"`；也是命令参数，故可反序列化。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum CommentSort {
    /// 按时间正序。
    Asc = 0,
    /// 按时间倒序。
    Desc = 1,
    /// 热门序。
    Hot = 2,
}

/// 楼中楼（一条回复楼层的回复）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    /// 楼中楼 id（pid）。
    pub id: i64,
    /// 发布者。
    pub author: UserCard,
    /// 发布者 user_id。
    pub author_id: i64,
    /// 被回复者的 user_id；0 表示直接回复楼层（正文里的「回复 @xxx :」前缀已拆掉）。
    pub reply_to_user_id: i64,
    /// 正文内容碎片。
    pub contents: Vec<ContentFragment>,
    /// 正文纯文本摘要。
    pub text: String,
    /// 所在楼层数。
    pub floor: i64,
    /// 点赞数。
    pub agree: i64,
    /// 当前账号是否已点赞（登录态才有意义）。
    pub has_agree: bool,
    /// 点踩数。
    pub disagree: i64,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
    /// 是否楼主。
    pub is_thread_author: bool,
}

/// 楼中楼列表页。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentPage {
    /// 吧信息。
    pub forum: ForumCard,
    /// 所在主题帖。
    pub thread: CommentThreadMeta,
    /// 所在楼层。
    pub floor: CommentFloorMeta,
    /// 分页信息。
    pub page: CommentPageInfo,
    /// 本页楼中楼。
    pub comments: Vec<Comment>,
}

/// 楼中楼页所在的主题帖信息（对照 aiotieba `Thread_c`）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentThreadMeta {
    /// 主题帖 tid。
    pub id: i64,
    /// 标题。
    pub title: String,
    /// 楼主。
    pub author: UserCard,
    /// 楼主 user_id。
    pub author_id: i64,
    /// 回复数。
    pub reply_num: i64,
    /// 未删除的楼层数。
    pub floor_num: i64,
}

/// 楼中楼页所在的楼层信息（对照 aiotieba `Post_c`）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentFloorMeta {
    /// 楼层 pid。
    pub id: i64,
    /// 楼层数。
    pub floor: i64,
    /// 楼层作者。
    pub author: UserCard,
    /// 楼层小尾巴文本。
    pub sign: String,
    /// 楼层点赞数。
    pub agree: i64,
    /// 楼层点踩数。
    pub disagree: i64,
    /// 楼层创建时间（Unix 秒）。
    pub create_time: i64,
}

/// 楼中楼分页信息（对照 aiotieba `Page_c`：`has_more` / `has_prev`
/// 按页码推算而不是取 proto 原始字段；第 1 页服务端返回 `current_page = 0`）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentPageInfo {
    /// 页大小。
    pub page_size: u32,
    /// 当前页码（服务端从 0 开始计第 1 页）。
    pub current_page: u32,
    /// 总页数。
    pub total_page: u32,
    /// 楼中楼总数。
    pub total_count: u32,
    /// 是否还有下一页（current_page < total_page）。
    pub has_more: bool,
    /// 是否有上一页（current_page > 1）。
    pub has_prev: bool,
}

/// `SubPostList` proto 解析出的楼中楼原始数据（作者信息待调用方按来源补齐）。
pub(crate) struct RawComment {
    /// 楼中楼 id。
    pub id: i64,
    /// 发布者 user_id。
    pub author_id: i64,
    /// 被回复者 user_id（0 = 直接回复楼层）。
    pub reply_to_user_id: i64,
    /// 正文碎片（已拆掉「回复 @xxx :」前缀）。
    pub contents: Vec<ContentFragment>,
    /// 点赞数。
    pub agree: i64,
    /// 当前账号是否已点赞。
    pub has_agree: bool,
    /// 点踩数。
    pub disagree: i64,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
}

/// 拉取指定楼层的楼中楼列表。
///
/// `page` 从 1 起。`pid` 一般传所在楼层的 pid；`is_comment = true` 时 `pid`
/// 传楼中楼的 pid，服务端返回它附近的楼中楼列表（对照 aiotieba 的
/// `is_comment` 参数：true 时写入 proto 的 `spid`，false 时写入 `pid`）。
/// 公共请求参数统一经 [`Session::common_req`] 构造（游客时 BDUSS 为空串）。
pub async fn get_comments(
    client: &ApiClient,
    session: &Session,
    tid: i64,
    pid: i64,
    page: u32,
    is_comment: bool,
    sort: CommentSort,
) -> Result<CommentPage, TiebaError> {
    let req = build_request(session, tid, pid, page, is_comment, sort)?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;

    let res = tb::PbFloorResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("PbFloorResIdl: {err}")))?;

    parse_comment_page(res)
}

/// 构造请求消息并校验参数。
fn build_request(
    session: &Session,
    tid: i64,
    pid: i64,
    page: u32,
    is_comment: bool,
    sort: CommentSort,
) -> Result<tb::PbFloorReqIdl, TiebaError> {
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    let pn = to_i32(page, "page")?;

    Ok(tb::PbFloorReqIdl {
        data: Some(tb::pb_floor_req_idl::DataReq {
            kz: tid,
            pid: if is_comment { 0 } else { pid },
            spid: if is_comment { pid } else { 0 },
            pn,
            sort: sort as i32,
            common: Some(session.common_req(LATEST_VERSION)),
        }),
    })
}

fn to_i32(value: u32, what: &str) -> Result<i32, TiebaError> {
    i32::try_from(value).map_err(|_| TiebaError::InvalidInput(format!("{what} 超出范围: {value}")))
}

/// 从 `SubPostList` proto 解析楼中楼原始数据，并拆掉「回复 @xxx :」前缀。
pub(crate) fn parse_sub_post(sub: &tb::SubPostList) -> RawComment {
    let mut contents = build_fragments(&sub.content);
    let reply_to_user_id = split_reply_prefix(&mut contents, &sub.content);
    RawComment {
        id: sub.id,
        author_id: sub.author_id,
        reply_to_user_id,
        contents,
        agree: sub.agree.as_ref().map_or(0, |agree| agree.agree_num),
        has_agree: sub.agree.as_ref().is_some_and(|agree| agree.has_agree == 1),
        disagree: sub.agree.as_ref().map_or(0, |agree| agree.disagree_num),
        create_time: i64::from(sub.time),
    }
}

/// 把「回复 @xxx :」前缀拆成 reply_to（对照 aiotieba `Comment.from_proto`）：
/// 首碎片为「回复 」文本且第 2 个内容的 uid 非 0 时，去掉前两个碎片，
/// 并把剩余首个文本碎片开头的「 :」去掉，返回被回复者 uid。
fn split_reply_prefix(contents: &mut Vec<ContentFragment>, raw: &[tb::PbContent]) -> i64 {
    let is_reply_prefix = matches!(
        contents.first(),
        Some(ContentFragment::Text { text }) if text == "回复 "
    ) && raw.get(1).is_some_and(|c| c.uid != 0);
    if !is_reply_prefix {
        return 0;
    }

    let reply_to_user_id = raw[1].uid;
    contents.drain(0..2.min(contents.len()));
    if let Some(ContentFragment::Text { text }) = contents.first_mut()
        && let Some(rest) = text.strip_prefix(" :")
    {
        *text = rest.to_owned();
    }
    reply_to_user_id
}

/// 把原始数据补齐作者与上下文，得到可下发的 [`Comment`]。
pub(crate) fn finish_comment(
    raw: RawComment,
    author: UserCard,
    thread_author_id: i64,
    floor: i64,
) -> Comment {
    let text = fragments_text(&raw.contents);
    Comment {
        id: raw.id,
        author_id: raw.author_id,
        reply_to_user_id: raw.reply_to_user_id,
        contents: raw.contents,
        text,
        agree: raw.agree,
        has_agree: raw.has_agree,
        disagree: raw.disagree,
        create_time: raw.create_time,
        author,
        floor,
        is_thread_author: thread_author_id == raw.author_id,
    }
}

/// 把响应消息归一化为 DTO（对照 aiotieba `Comments.from_proto`）。
fn parse_comment_page(res: tb::PbFloorResIdl) -> Result<CommentPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("PbFloorResIdl 缺少 data".to_owned()))?;

    let forum = build_forum(&data.forum.unwrap_or_default());
    let thread_proto = data.thread.unwrap_or_default();
    let post_proto = data.post.unwrap_or_default();
    let page_proto = data.page.unwrap_or_default();

    let thread_author = thread_proto.author.as_ref().map_or(0, |user| user.id);
    let thread = CommentThreadMeta {
        id: thread_proto.id,
        title: thread_proto.title.clone(),
        author: thread_proto
            .author
            .as_ref()
            .map(build_user)
            .unwrap_or_default(),
        author_id: thread_author,
        reply_num: i64::from(thread_proto.reply_num),
        floor_num: i64::from(thread_proto.valid_post_num),
    };
    let floor = CommentFloorMeta {
        id: post_proto.id,
        floor: i64::from(post_proto.floor),
        author: post_proto
            .author
            .as_ref()
            .map(build_user)
            .unwrap_or_default(),
        sign: signature_text(&post_proto),
        agree: post_proto.agree.as_ref().map_or(0, |agree| agree.agree_num),
        disagree: post_proto
            .agree
            .as_ref()
            .map_or(0, |agree| agree.disagree_num),
        create_time: i64::from(post_proto.time),
    };

    let current_page = page_proto.current_page.max(0) as u32;
    let total_page = page_proto.total_page.max(0) as u32;
    let page = CommentPageInfo {
        page_size: page_proto.page_size.max(0) as u32,
        current_page,
        total_page,
        total_count: page_proto.total_count.max(0) as u32,
        // 对照 aiotieba Page_c：按页码推算，不取 proto 原始字段
        has_more: current_page < total_page,
        has_prev: current_page > 1,
    };

    let comments = data
        .subpost_list
        .iter()
        .map(|sub| {
            let raw = parse_sub_post(sub);
            let author = sub.author.as_ref().map(build_user).unwrap_or_default();
            // 实测 pb/floor 的 SubPostList.author_id 常为 0，用内嵌 author 的 id 兜底
            let author_id = if raw.author_id != 0 {
                raw.author_id
            } else {
                author.user_id
            };
            finish_comment(
                RawComment { author_id, ..raw },
                author,
                thread_author,
                floor.floor,
            )
        })
        .collect();

    Ok(CommentPage {
        forum,
        thread,
        floor,
        page,
        comments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;
    use crate::session::test_support::fake_creds;

    fn guest() -> Session {
        Session::default()
    }

    fn data(req: &tb::PbFloorReqIdl) -> &tb::pb_floor_req_idl::DataReq {
        req.data.as_ref().expect("应有 data")
    }

    fn common(req: &tb::PbFloorReqIdl) -> &tb::CommonReq {
        data(req).common.as_ref().expect("应有 common")
    }

    #[test]
    fn 请求字段与协议一致() {
        let req = build_request(&guest(), 100, 200, 2, false, CommentSort::Hot).unwrap();
        let d = data(&req);
        assert_eq!(d.kz, 100);
        assert_eq!(d.pid, 200);
        assert_eq!(d.spid, 0);
        assert_eq!(d.pn, 2);
        assert_eq!(d.sort, 2);
        // get_comments 用默认版本号（不是 LEGACY_VERSION）
        assert_eq!(common(&req).client_version, LATEST_VERSION);
        assert_eq!(common(&req).client_type, CLIENT_TYPE_ANDROID);
        assert!(common(&req).bduss.is_empty());
    }

    #[test]
    fn is_comment时pid写进spid() {
        let req = build_request(&guest(), 100, 200, 1, true, CommentSort::Asc).unwrap();
        let d = data(&req);
        assert_eq!(d.spid, 200);
        assert_eq!(d.pid, 0);
        assert_eq!(d.sort, 0);

        // 登录态的 BDUSS 经 common_req 进入请求
        let logged = Session {
            creds: Some(fake_creds()),
            ..Session::default()
        };
        assert_eq!(
            common(&build_request(&logged, 100, 200, 1, false, CommentSort::Asc).unwrap()).bduss,
            "FAKE_BDUSS_FOR_TEST"
        );
    }

    #[test]
    fn 页码越界被拒绝() {
        assert!(matches!(
            build_request(&guest(), 100, 200, 0, false, CommentSort::Asc),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    /// 构造「回复 @某人 : 正文」的原始内容。
    fn reply_sub_post() -> tb::SubPostList {
        tb::SubPostList {
            id: 11,
            content: vec![
                tb::PbContent {
                    r#type: 0,
                    text: "回复 ".to_owned(),
                    ..Default::default()
                },
                tb::PbContent {
                    r#type: 4,
                    text: "@某人".to_owned(),
                    uid: 33,
                    ..Default::default()
                },
                tb::PbContent {
                    r#type: 0,
                    text: " :说得好".to_owned(),
                    ..Default::default()
                },
            ],
            author_id: 44,
            time: 1700000000,
            agree: Some(tb::Agree {
                agree_num: 3,
                disagree_num: 1,
                ..tb::Agree::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn 回复前缀拆成reply_to() {
        let raw = parse_sub_post(&reply_sub_post());
        assert_eq!(raw.reply_to_user_id, 33);
        assert_eq!(raw.contents.len(), 1);
        assert!(matches!(
            &raw.contents[0],
            ContentFragment::Text { text } if text == "说得好"
        ));
        let comment = finish_comment(raw, UserCard::default(), 44, 5);
        assert_eq!(comment.text, "说得好");
        assert_eq!(comment.floor, 5);
        assert!(comment.is_thread_author);
        assert_eq!(comment.agree, 3);
    }

    #[test]
    fn 无前缀的楼中楼保持原样() {
        let mut sub = reply_sub_post();
        sub.content = vec![tb::PbContent {
            r#type: 0,
            text: "直接回复".to_owned(),
            ..Default::default()
        }];
        let raw = parse_sub_post(&sub);
        assert_eq!(raw.reply_to_user_id, 0);
        assert_eq!(raw.contents.len(), 1);

        // 「回复 」后面 uid 为 0 时不拆
        let mut zero_uid = reply_sub_post();
        zero_uid.content[1].uid = 0;
        let raw = parse_sub_post(&zero_uid);
        assert_eq!(raw.reply_to_user_id, 0);
        assert_eq!(raw.contents.len(), 3);
    }

    fn res_with(data: Option<tb::pb_floor_res_idl::DataRes>) -> tb::PbFloorResIdl {
        tb::PbFloorResIdl { error: None, data }
    }

    fn data_res() -> tb::pb_floor_res_idl::DataRes {
        tb::pb_floor_res_idl::DataRes {
            forum: Some(tb::SimpleForum {
                id: 3056531,
                name: "csgo".to_owned(),
                ..Default::default()
            }),
            page: Some(tb::Page {
                page_size: 30,
                current_page: 1,
                total_count: 40,
                total_page: 2,
                ..Default::default()
            }),
            post: Some(tb::Post {
                id: 200,
                floor: 3,
                time: 1700000001,
                author: Some(tb::User {
                    id: 55,
                    name: "楼主层".to_owned(),
                    ..Default::default()
                }),
                signature: Some(tb::post::SignatureData {
                    content: vec![tb::post::signature_data::SignatureContent {
                        r#type: 0,
                        text: "来自 iPhone".to_owned(),
                    }],
                }),
                ..Default::default()
            }),
            subpost_list: vec![reply_sub_post()],
            thread: Some(tb::ThreadInfo {
                id: 100,
                title: "标题".to_owned(),
                reply_num: 10,
                valid_post_num: 8,
                author: Some(tb::User {
                    id: 44,
                    name: "作者".to_owned(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        }
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::PbFloorResIdl {
            error: Some(tb::Error {
                errorno: 5,
                errmsg: "楼层不存在".to_owned(),
            }),
            data: None,
        };
        match parse_comment_page(res) {
            Err(TiebaError::Api { code: 5, message }) => assert_eq!(message, "楼层不存在"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_comment_page(res_with(None)),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 楼中楼页解析() {
        let page = parse_comment_page(res_with(Some(data_res()))).unwrap();
        assert_eq!(page.forum.id, 3056531);
        assert_eq!(page.thread.id, 100);
        assert_eq!(page.thread.author_id, 44);
        assert_eq!(page.thread.floor_num, 8);
        assert_eq!(page.floor.id, 200);
        assert_eq!(page.floor.floor, 3);
        assert_eq!(page.floor.sign, "来自 iPhone");
        // Page_c 语义：current_page=1 时无上一页
        assert!(!page.page.has_prev);
        assert!(page.page.has_more);
        assert_eq!(page.page.total_count, 40);

        assert_eq!(page.comments.len(), 1);
        let comment = &page.comments[0];
        // reply_sub_post 没有内嵌 author，作者卡片为默认值
        assert_eq!(comment.author.user_id, 0);
        assert_eq!(comment.author_id, 44);
        assert_eq!(comment.reply_to_user_id, 33);
        assert_eq!(comment.floor, 3);
        assert!(comment.is_thread_author); // author_id=44 == 楼主
    }

    #[test]
    fn 楼中楼作者来自sub_author() {
        let mut sub = reply_sub_post();
        sub.author = Some(tb::User {
            id: 44,
            name: "张三".to_owned(),
            name_show: "三三".to_owned(),
            ..Default::default()
        });
        let mut res = data_res();
        res.subpost_list = vec![sub];
        let page = parse_comment_page(res_with(Some(res))).unwrap();
        let comment = &page.comments[0];
        assert_eq!(comment.author.user_id, 44);
        assert_eq!(comment.author.show_name(), "三三");
    }

    #[test]
    fn author_id为0时用内嵌author的id兜底() {
        // 实测 pb/floor 的 SubPostList.author_id 常为 0
        let mut sub = reply_sub_post();
        sub.author_id = 0;
        sub.author = Some(tb::User {
            id: 66,
            name: "内嵌作者".to_owned(),
            ..Default::default()
        });
        let mut res = data_res();
        res.subpost_list = vec![sub];
        let page = parse_comment_page(res_with(Some(res))).unwrap();
        assert_eq!(page.comments[0].author_id, 66);
    }
}
