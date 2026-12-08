//! 回复我的（`c/u/feed/replyme`，protobuf 通道，cmd=303007）。
//!
//! 移植自 aiotieba（The Unlicense）`api/get_replys`（`_api.py::pack_proto` +
//! `_classdef.py::Replys`）。请求为 `ReplyMeReqIdl{data:{pn, common}}`（proto 已有，
//! 与 aiotieba 的字段一致；aiotieba 只发 BDUSS，实测只带 BDUSS 也能取到，这里沿用
//! 本组其他接口的做法，有 STOKEN 时一并带上）。解析对照其 `Reply` / `Contents_rep` /
//! `Post_rep` / `Thread_rep`：
//! - 回复自己的正文取 `new_floor_info` 最后一层，原样保留（不去引用头，
//!   「@某人： 」正是「回复给谁」）；
//! - 被引用的父级楼层取 `[-2]`（`new_floor_info` 多于 2 层时），主题帖首楼取 `[0]`
//!   （多于 1 层时），这两处去掉开头的引用头；
//! - 展示文本由文本（0）与 @（4）碎片拼接，表情（2）与图片不计。
//!
//! 与 aiotieba 的一处差异：链接碎片（3）在 aiotieba 的 `Contents_rep` 里归为未知碎片、
//! 不进文本；这里取链接标题（标题为空时取原链接），与「@ 我的」一致，
//! 免得带链接的回复在预览里缺一段。

use prost::Message;
use serde::Serialize;

use super::{MessageQuotePost, MessageQuoteThread, UserBrief, link_text, trim_portrait};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_replys` 的命令号。
const CMD: u32 = 303007;
/// `get_replys` 的接口路径。
const PATH: &str = "/c/u/feed/replyme";

/// 一条回复我的消息。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReplyItem {
    /// 回复内容的文本（取 new_floor_info 最后一层的文本碎片，保留「@某人： 」头）。
    pub text: String,
    /// 所在吧名。
    pub forum_name: String,
    /// 所在主题帖 id。
    pub thread_id: i64,
    /// 回复你的那一层 id。
    pub post_id: i64,
    /// 回复你的人。
    pub user: UserBrief,
    /// 被回复的父级楼层（直接回复主题帖楼层时为 null）。
    pub quote_post: Option<MessageQuotePost>,
    /// 所在主题帖的首楼（被回复的帖子正文）。
    pub quote_thread: Option<MessageQuoteThread>,
    /// 是否楼中楼（is_floor：1 楼中楼回复 / 0 直接回在帖内楼层）。
    pub is_floor: bool,
    /// 回复时间（Unix 秒）。
    pub create_time: i64,
}

/// 回复我的页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepliesPage {
    /// 当前页码。
    pub current_page: i64,
    /// 是否有后继页。
    pub has_more: bool,
    /// 是否有前驱页。
    pub has_prev: bool,
    /// 本页条目。
    pub items: Vec<ReplyItem>,
}

/// 拉取回复我的列表（需登录态）。`page` 从 1 起。
pub async fn get_replys(
    client: &ApiClient,
    session: &Session,
    page: u32,
) -> Result<RepliesPage, TiebaError> {
    let req = build_request(session.common_req_with_stoken(LATEST_VERSION), page);
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::ReplyMeResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("ReplyMeResIdl: {err}")))?;
    parse_replys(res)
}

/// 构造回复我的请求（纯函数），对照 aiotieba `pack_proto`；页码最小为 1。
fn build_request(common: tb::CommonReq, page: u32) -> tb::ReplyMeReqIdl {
    tb::ReplyMeReqIdl {
        data: Some(tb::reply_me_req_idl::DataReq {
            pn: page.max(1) as i32,
            common: Some(common),
        }),
    }
}

/// 解析回复我的响应（纯函数）。
fn parse_replys(res: tb::ReplyMeResIdl) -> Result<RepliesPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("ReplyMeResIdl 缺少 data".to_owned()))?;

    let page = data.page.as_ref();
    let items = data.reply_list.iter().map(parse_reply_item).collect();
    Ok(RepliesPage {
        current_page: page.map_or(0, |page| i64::from(page.current_page)),
        has_more: page.is_some_and(|page| page.has_more != 0),
        has_prev: page.is_some_and(|page| page.has_prev != 0),
        items,
    })
}

type NewFloorInfo = tb::reply_me_res_idl::data_res::reply_list::NewFloorInfo;

/// 某一层的展示文本碎片：(是否 @ 碎片, 文本)。
/// 计入文本的是文本（0）与 @（4）碎片，外加链接（3，取标题）；表情与图片不计。
fn floor_frags(floors: &[NewFloorInfo]) -> Vec<(bool, String)> {
    let Some(last) = floors.last() else {
        return Vec::new();
    };
    last.content
        .iter()
        .filter_map(|content| match content.r#type {
            0 => Some((false, content.text.clone())),
            4 => Some((true, content.text.clone())),
            3 => Some((false, link_text(&content.text, &content.link))),
            _ => None,
        })
        .collect()
}

/// 去掉被引用内容开头的「@某人： 」引用头（对照 aiotieba `_strip_quote_header`）：
/// 首碎片是 @、第二个是普通文本且以 ": " 开头时，去掉该前缀，并按剩余文本
/// 是否为空决定连带丢弃 1 或 2 个碎片。
fn strip_quote_header(frags: &mut Vec<(bool, String)>) {
    if frags.len() < 2 || !frags[0].0 || frags[1].0 {
        return;
    }
    let second = &mut frags[1].1;
    let Some(rest) = second.strip_prefix(": ") else {
        return;
    };
    let (skip, rest) = (if rest.is_empty() { 2 } else { 1 }, rest.to_owned());
    *second = rest;
    frags.drain(0..skip);
}

/// `new_floor_info` 里某一层的展示文本；`quoted` 为真时去掉引用头（只用于被引用的楼层）。
fn floor_text(floors: &[NewFloorInfo], quoted: bool) -> String {
    let mut frags = floor_frags(floors);
    if quoted {
        strip_quote_header(&mut frags);
    }
    frags.into_iter().map(|(_, text)| text).collect()
}

/// 解析一条回复消息（纯函数）。
fn parse_reply_item(item: &tb::reply_me_res_idl::data_res::ReplyList) -> ReplyItem {
    let floors = &item.new_floor_info;
    // aiotieba Post_rep：new_floor_info 长于 2 时取倒数第二个为父级楼层
    let quote_post = (floors.len() > 2).then(|| MessageQuotePost {
        post_id: item.quote_pid as i64,
        text: floor_text(&floors[..floors.len() - 1], true),
        user: item.quote_user.as_ref().map(|user| UserBrief {
            id: user.id,
            name: user.name.clone(),
            nick_name: user.name_show.clone(),
            portrait: trim_portrait(&user.portrait),
        }),
    });
    // aiotieba Thread_rep：new_floor_info 多于 1 层时取第一个为帖子首楼
    // （只有 1 层时它就是回复自己，不能再当成「首楼引用」展示一遍）
    let quote_thread = (floors.len() > 1).then(|| MessageQuoteThread {
        thread_id: item.thread_id as i64,
        text: floor_text(&floors[..1], true),
        author: item.thread_author_user.as_ref().map(|user| UserBrief {
            id: user.id,
            name: user.name.clone(),
            nick_name: user.name_show.clone(),
            portrait: trim_portrait(&user.portrait),
        }),
    });
    let replyer = item.replyer.as_ref();
    ReplyItem {
        // 本层正文：new_floor_info 最后一层，不去引用头
        text: floor_text(floors, false),
        forum_name: item.fname.clone(),
        thread_id: item.thread_id as i64,
        post_id: item.post_id as i64,
        user: UserBrief {
            id: replyer.map_or(0, |user| user.id),
            name: replyer.map_or_else(String::new, |user| user.name.clone()),
            nick_name: replyer.map_or_else(String::new, |user| user.name_show.clone()),
            portrait: replyer.map_or_else(String::new, |user| trim_portrait(&user.portrait)),
        },
        quote_post,
        quote_thread,
        is_floor: item.is_floor != 0,
        create_time: i64::from(item.time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pb_text(text: &str) -> tb::PbContent {
        tb::PbContent {
            r#type: 0,
            text: text.to_owned(),
            ..tb::PbContent::default()
        }
    }

    fn pb_at(text: &str) -> tb::PbContent {
        tb::PbContent {
            r#type: 4,
            text: text.to_owned(),
            ..tb::PbContent::default()
        }
    }

    fn pb_emoji() -> tb::PbContent {
        tb::PbContent {
            r#type: 2,
            text: "b0".to_owned(),
            ..tb::PbContent::default()
        }
    }

    fn pb_link(title: &str, link: &str) -> tb::PbContent {
        tb::PbContent {
            r#type: 3,
            text: title.to_owned(),
            link: link.to_owned(),
            ..tb::PbContent::default()
        }
    }

    fn floor(frags: Vec<tb::PbContent>) -> NewFloorInfo {
        NewFloorInfo { content: frags }
    }

    fn user(id: i64, name_show: &str) -> tb::User {
        tb::User {
            id,
            name_show: name_show.to_owned(),
            portrait: format!("tb.1.{id}/x?settled=xxxx"),
            ..tb::User::default()
        }
    }

    fn reply_item() -> tb::reply_me_res_idl::data_res::ReplyList {
        tb::reply_me_res_idl::data_res::ReplyList {
            thread_id: 100,
            post_id: 200,
            time: 1_700_000_000,
            fname: "csgo".to_owned(),
            is_floor: 1,
            quote_pid: 199,
            replyer: Some(user(42, "昵称")),
            quote_user: Some(user(8, "楼主昵称")),
            thread_author_user: Some(user(8, "楼主昵称")),
            new_floor_info: vec![
                floor(vec![pb_at("@你"), pb_text(": "), pb_text("首楼正文")]),
                floor(vec![pb_text("父楼层正文")]),
                floor(vec![
                    pb_at("@楼主"),
                    pb_text(": "),
                    pb_text("本层正文"),
                    pb_emoji(),
                ]),
            ],
            ..tb::reply_me_res_idl::data_res::ReplyList::default()
        }
    }

    #[test]
    fn 请求页码与公共参数() {
        // 版本号用最新（aiotieba `pack_proto`）；页码最小为 1
        let session = Session::default();
        let req = build_request(session.common_req_with_stoken(LATEST_VERSION), 2);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.pn, 2);
        let common = d.common.as_ref().unwrap();
        assert_eq!(common.client_version, LATEST_VERSION);
        assert!(common.bduss.is_empty());
        let req = build_request(tb::CommonReq::default(), 0);
        assert_eq!(req.data.as_ref().unwrap().pn, 1);
    }

    #[test]
    fn 引用头剩余为空时连带丢弃两个碎片() {
        let mut frags = vec![
            (true, "@甲".to_owned()),
            (false, ": ".to_owned()),
            (false, "正文".to_owned()),
        ];
        strip_quote_header(&mut frags);
        let text: String = frags.into_iter().map(|(_, text)| text).collect();
        assert_eq!(text, "正文");
    }

    #[test]
    fn 引用头去掉后仍有文本时只丢一个碎片() {
        // 第二个碎片去掉 ": " 后还有内容：保留它
        let mut frags = vec![
            (true, "@甲".to_owned()),
            (false, ": 接着说".to_owned()),
            (false, "正文".to_owned()),
        ];
        strip_quote_header(&mut frags);
        let text: String = frags.into_iter().map(|(_, text)| text).collect();
        assert_eq!(text, "接着说正文");
    }

    #[test]
    fn 不以引用头开头时不动() {
        let mut frags = vec![(false, ": 正文".to_owned()), (false, "x".to_owned())];
        strip_quote_header(&mut frags);
        let text: String = frags.into_iter().map(|(_, text)| text).collect();
        assert_eq!(text, ": 正文x");
        // 首碎片是 @ 但第二个不是 ": " 开头
        let mut frags = vec![(true, "@甲".to_owned()), (false, "你好".to_owned())];
        strip_quote_header(&mut frags);
        let text: String = frags.into_iter().map(|(_, text)| text).collect();
        assert_eq!(text, "@甲你好");
    }

    #[test]
    fn 解析回复列表() {
        let res = tb::ReplyMeResIdl {
            error: None,
            data: Some(tb::reply_me_res_idl::DataRes {
                page: Some(tb::Page {
                    current_page: 1,
                    has_more: 1,
                    has_prev: 0,
                    ..tb::Page::default()
                }),
                reply_list: vec![reply_item()],
            }),
        };
        let page = parse_replys(res).unwrap();
        assert_eq!(page.current_page, 1);
        assert!(page.has_more);
        assert!(!page.has_prev);
        assert_eq!(page.items.len(), 1);
        let item = &page.items[0];
        // 本层正文 = new_floor_info 最后一层；保留 @ 头；表情不计入
        assert_eq!(item.text, "@楼主: 本层正文");
        assert_eq!(item.forum_name, "csgo");
        assert_eq!(item.thread_id, 100);
        assert_eq!(item.post_id, 200);
        assert_eq!(item.user.id, 42);
        assert_eq!(item.user.nick_name, "昵称");
        assert_eq!(item.user.portrait, "tb.1.42/x");
        assert!(item.is_floor);
        assert_eq!(item.create_time, 1_700_000_000);
        // 帖子首楼取第 0 层，引用头被去掉
        let thread = item.quote_thread.as_ref().unwrap();
        assert_eq!(thread.thread_id, 100);
        assert_eq!(thread.text, "首楼正文");
        assert_eq!(thread.author.as_ref().unwrap().nick_name, "楼主昵称");
        // 父楼层取倒数第 2 层
        let post = item.quote_post.as_ref().unwrap();
        assert_eq!(post.post_id, 199);
        assert_eq!(post.text, "父楼层正文");
    }

    #[test]
    fn 链接碎片取标题() {
        let floors = vec![floor(vec![
            pb_text("看这个 "),
            pb_link("帖子标题", "https://tieba.baidu.com/p/1"),
            pb_link("", "https://x.com/y"),
        ])];
        assert_eq!(floor_text(&floors, false), "看这个 帖子标题https://x.com/y");
    }

    #[test]
    fn 只有一层时不带首楼引用() {
        // aiotieba Thread_rep：new_floor_info 多于 1 层才取首楼；只有本层时不能再当成引用
        let mut item = reply_item();
        item.new_floor_info = vec![floor(vec![pb_text("只有本层")])];
        let res = tb::ReplyMeResIdl {
            error: None,
            data: Some(tb::reply_me_res_idl::DataRes {
                page: None,
                reply_list: vec![item],
            }),
        };
        let page = parse_replys(res).unwrap();
        let item = &page.items[0];
        assert_eq!(item.text, "只有本层");
        assert!(item.quote_post.is_none());
        assert!(item.quote_thread.is_none());
        // page 缺失给默认值
        assert_eq!(page.current_page, 0);
        assert!(!page.has_more);
    }

    #[test]
    fn 只有两层时带首楼不带父楼层() {
        let mut item = reply_item();
        item.new_floor_info = vec![
            floor(vec![pb_at("@你"), pb_text(": "), pb_text("首楼正文")]),
            floor(vec![pb_text("本层正文")]),
        ];
        let res = tb::ReplyMeResIdl {
            error: None,
            data: Some(tb::reply_me_res_idl::DataRes {
                reply_list: vec![item],
                ..tb::reply_me_res_idl::DataRes::default()
            }),
        };
        let page = parse_replys(res).unwrap();
        let item = &page.items[0];
        assert!(item.quote_post.is_none());
        assert_eq!(item.quote_thread.as_ref().unwrap().text, "首楼正文");
    }

    #[test]
    fn 空new_floor_info文本为空且无引用() {
        let mut item = reply_item();
        item.new_floor_info = vec![];
        let res = tb::ReplyMeResIdl {
            error: None,
            data: Some(tb::reply_me_res_idl::DataRes {
                page: None,
                reply_list: vec![item],
            }),
        };
        let page = parse_replys(res).unwrap();
        let item = &page.items[0];
        assert!(item.text.is_empty());
        assert!(item.quote_post.is_none());
        assert!(item.quote_thread.is_none());
    }

    #[test]
    fn 业务错误透传() {
        let res = tb::ReplyMeResIdl {
            error: Some(tb::Error {
                errorno: 400001,
                errmsg: "请重新登录".to_owned(),
            }),
            data: None,
        };
        match parse_replys(res) {
            Err(TiebaError::Api {
                code: 400001,
                message,
            }) => assert_eq!(message, "请重新登录"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 缺数据时报错() {
        assert!(matches!(
            parse_replys(tb::ReplyMeResIdl::default()),
            Err(TiebaError::Decode(_))
        ));
    }
}
