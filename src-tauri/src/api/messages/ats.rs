//! @ 我的（`c/u/feed/atme`，App 主机网页签名表单通道，JSON 响应）。
//!
//! 移植自 aiotieba（The Unlicense）`api/get_ats`（`_api.py` + `_classdef.py`）：
//! 请求只带 `pn`，经 `pack_web_sign_form_request`（本项目
//! [`ApiClient::app_web_form`]）发送；解析对照其 `Ats` / `At` / `Contents_at` /
//! `Post_at` / `Thread_at`。Oolong 同名接口走 App 盐签名表单且字段较少，
//! 取 aiotieba 的通道与解析。
//!
//! 与 aiotieba 的差异：链接碎片 aiotieba 取原链接进文本，这里取链接标题
//! （与「回复我的」一致）；`title`（Oolong 的 `FeedItem` 有此字段）一并取用。

use serde::Serialize;
use serde_json::Value;

use super::{
    MessageQuotePost, MessageQuoteThread, MessageThreadRef, UserBrief, link_text, trim_portrait,
};
use crate::api::{json_i64, json_str};
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

/// `get_ats` 的接口路径。
const PATH: &str = "/c/u/feed/atme";

/// 一条 @ 我的消息。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AtItem {
    /// @ 消息的预览文本（服务端拼好的 `content`）。
    pub text: String,
    /// @ 所在的主题帖（吧、帖子、标题）。
    pub thread: MessageThreadRef,
    /// 包含这条 @ 的那一层的 id。
    pub post_id: i64,
    /// @ 你的人。
    pub user: UserBrief,
    /// 被回复的父级楼层（你在其中被 @；无父级楼层时为 null）。
    pub quote_post: Option<MessageQuotePost>,
    /// 所在主题帖的首楼（被引用的帖子正文）。
    pub quote_thread: Option<MessageQuoteThread>,
    /// 帖子对象类型，aiotieba `ContentType` 的原值：1 主题帖 / 2 楼层 / 3 楼中楼；未知为 0。
    /// 注意与「收到的赞」的 `kind` 取值含义不同。
    /// 2026-12-08 实测：取 2 的条目都定位为帖内楼层；取 3 的条目都带父楼层（帖子已删，未能逐条定位）。
    pub kind: i32,
    /// 时间（Unix 秒）。
    pub create_time: i64,
}

/// @ 我的页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AtsPage {
    /// 当前页码。
    pub current_page: i64,
    /// 是否有后继页。
    pub has_more: bool,
    /// 是否有前驱页。
    pub has_prev: bool,
    /// 本页条目。
    pub items: Vec<AtItem>,
}

/// 拉取 @ 我的列表（需登录态）。`page` 从 1 起（小于 1 按 1 处理）。
pub async fn get_ats(
    client: &ApiClient,
    session: &Session,
    page: u32,
) -> Result<AtsPage, TiebaError> {
    // 对照 aiotieba get_ats：只带 pn；凭据走 Cookie（只带 BDUSS）
    let value = client
        .app_web_form(
            PATH,
            &[("pn".to_owned(), page.max(1).to_string())],
            session.creds.as_ref(),
            None,
        )
        .await?;
    parse_ats(&value)
}

// ---- JSON 解析（纯函数）----

/// 内容碎片。与 aiotieba `Contents_at` 一致：文本 / @ / 链接计入展示文本，
/// 表情与图片不计入。
#[derive(Debug, Clone, PartialEq, Eq)]
enum JsonFrag {
    /// 普通文本。
    Text(String),
    /// @ 碎片（text 为含 @ 的昵称）。
    At(String),
    /// 链接碎片（展示文本见 [`link_text`]）。
    Link(String),
    /// 表情碎片（不计入展示文本）。
    Emoji,
    /// 图片碎片（不计入展示文本）。
    Image,
}

impl JsonFrag {
    fn text(&self) -> &str {
        match self {
            JsonFrag::Text(text) | JsonFrag::At(text) | JsonFrag::Link(text) => text,
            JsonFrag::Emoji | JsonFrag::Image => "",
        }
    }
}

/// 解析内容碎片列表（纯函数）。分类顺序与 aiotieba `Contents_at.from_json` 一致：
/// 有 `src` 为图、有 `link` 为链接、`type=4` 为 @、`type=2` 为表情，其余为文本。
fn parse_frags(content: Option<&Value>) -> Vec<JsonFrag> {
    let Some(frags) = content.and_then(Value::as_array) else {
        return Vec::new();
    };
    frags
        .iter()
        .map(|frag| {
            if frag.get("src").is_some() {
                JsonFrag::Image
            } else if let Some(link) = frag.get("link").and_then(Value::as_str) {
                JsonFrag::Link(link_text(&json_str(frag.get("text")), link))
            } else if json_i64(frag.get("type")) == 4 {
                JsonFrag::At(json_str(frag.get("text")))
            } else if json_i64(frag.get("type")) == 2 {
                JsonFrag::Emoji
            } else {
                JsonFrag::Text(json_str(frag.get("text")))
            }
        })
        .collect()
}

/// 展示文本：文本 / @ / 链接碎片的拼接。
fn frags_text(frags: &[JsonFrag]) -> String {
    frags.iter().map(JsonFrag::text).collect()
}

/// 去掉被引用内容开头的「@某人： 」引用头（对照 aiotieba `_strip_quote_header`）：
/// 首碎片是 @、第二个是普通文本且以 ": " 开头时，去掉该前缀，并按剩余文本
/// 是否为空决定连带丢弃 1 或 2 个碎片。
fn strip_quote_header(frags: &mut Vec<JsonFrag>) {
    if frags.len() < 2 {
        return;
    }
    let JsonFrag::At(_) = &frags[0] else {
        return;
    };
    let JsonFrag::Text(text) = &mut frags[1] else {
        return;
    };
    let Some(rest) = text.strip_prefix(": ") else {
        return;
    };
    let rest = rest.to_owned();
    *text = rest;
    let skip = if text.is_empty() { 2 } else { 1 };
    frags.drain(0..skip);
}

/// 解析 @ 我的响应（纯函数）。
///
/// 缺字段一律给默认值；`at_list` 为空时服务端可能回空串而不是空数组
/// （Oolong 的 `FeedItemsSerializer` 专门处理过这一形态），两种都接受。
/// 但 `at_list` 与 `page` 都不存在时说明响应不是这个接口的正常形态
/// （比如被风控或登录过期后换了页面），按响应异常处理，不当成「没有消息」。
fn parse_ats(value: &Value) -> Result<AtsPage, TiebaError> {
    let at_list = value.get("at_list");
    let page = value.get("page");
    if at_list.is_none() && page.is_none() {
        return Err(TiebaError::Decode(
            "atme 响应既没有 at_list 也没有 page".to_owned(),
        ));
    }
    let items = match at_list {
        Some(Value::Array(list)) => list.iter().map(parse_at_item).collect(),
        // 空串 / 缺失 / 其他形态：按空页处理
        _ => Vec::new(),
    };
    Ok(AtsPage {
        current_page: json_i64(page.and_then(|p| p.get("current_page"))),
        has_more: json_i64(page.and_then(|p| p.get("has_more"))) != 0,
        has_prev: json_i64(page.and_then(|p| p.get("has_prev"))) != 0,
        items,
    })
}

/// 解析一条 @ 消息（纯函数）。
fn parse_at_item(map: &Value) -> AtItem {
    let floors = floor_frags(map);
    // aiotieba Post_at：new_floor_info 长于 2 时取倒数第二个（父级楼层正文）
    let quote_post = if floors.len() > 2 {
        let mut frags = floors[floors.len() - 2].clone();
        strip_quote_header(&mut frags);
        Some(MessageQuotePost {
            post_id: json_i64(map.get("quote_pid")),
            text: frags_text(&frags),
            user: Some(parse_user_brief(map.get("quote_user"))),
        })
    } else {
        None
    };
    // aiotieba Thread_at：new_floor_info 非空时取第一个（主题帖首楼正文）
    let quote_thread = (!floors.is_empty()).then(|| {
        let mut frags = floors[0].clone();
        strip_quote_header(&mut frags);
        MessageQuoteThread {
            thread_id: json_i64(map.get("thread_id")),
            text: frags_text(&frags),
            author: Some(parse_user_brief(map.get("thread_author_user"))),
        }
    });
    AtItem {
        text: json_str(map.get("content")),
        thread: MessageThreadRef {
            forum_id: json_i64(map.get("fid")),
            forum_name: json_str(map.get("fname")),
            thread_id: json_i64(map.get("thread_id")),
            title: json_str(map.get("title")),
        },
        post_id: json_i64(map.get("post_id")),
        user: parse_user_brief(map.get("replyer")),
        quote_post,
        quote_thread,
        kind: json_i64(map.get("type")) as i32,
        create_time: json_i64(map.get("time")),
    }
}

/// 从条目里取出 `new_floor_info[].content` 的碎片列表（每层一份）。
fn floor_frags(map: &Value) -> Vec<Vec<JsonFrag>> {
    map.get("new_floor_info")
        .and_then(Value::as_array)
        .map(|floors| {
            floors
                .iter()
                .map(|floor| parse_frags(floor.get("content")))
                .collect()
        })
        .unwrap_or_default()
}

/// 解析用户简要信息（id / name / name_show / portrait）。
fn parse_user_brief(value: Option<&Value>) -> UserBrief {
    let Some(map) = value else {
        return UserBrief::default();
    };
    UserBrief {
        id: json_i64(map.get("id")),
        name: json_str(map.get("name")),
        nick_name: json_str(map.get("name_show")),
        portrait: trim_portrait(&json_str(map.get("portrait"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn frag_text(t: &str) -> Value {
        json!({"type": 0, "text": t})
    }

    fn frag_at(t: &str) -> Value {
        json!({"type": 4, "text": t, "uid": 7, "portrait": "tb.1.7/x"})
    }

    fn frag_emoji() -> Value {
        json!({"type": 2, "text": "b0", "c": "滑稽"})
    }

    fn frag_link(title: &str, link: &str) -> Value {
        json!({"type": 3, "link": link, "text": title})
    }

    #[test]
    fn 碎片分类与展示文本() {
        let frags = parse_frags(Some(&json!([
            frag_at("@甲"),
            frag_text(": "),
            frag_text("正文"),
            frag_emoji(),
            json!({"type": 0, "src": "https://img/a.jpg"}),
            frag_link("链接标题", "https://x.com"),
            frag_link("", "https://y.com/z"),
        ])));
        // 图片 / 表情不计入文本；链接取标题，标题为空取原链接
        assert_eq!(frags_text(&frags), "@甲: 正文链接标题https://y.com/z");
    }

    #[test]
    fn 碎片缺失与空列表() {
        assert!(parse_frags(None).is_empty());
        assert!(parse_frags(Some(&json!(""))).is_empty());
    }

    #[test]
    fn 引用头去掉后文本为空时再丢一个碎片() {
        let mut frags = vec![
            JsonFrag::At("@甲".to_owned()),
            JsonFrag::Text(": ".to_owned()),
            JsonFrag::Text("回复内容".to_owned()),
        ];
        strip_quote_header(&mut frags);
        assert_eq!(frags_text(&frags), "回复内容");
    }

    #[test]
    fn 引用头去掉后仍有文本时只丢一个碎片() {
        let mut frags = vec![
            JsonFrag::At("@甲".to_owned()),
            JsonFrag::Text(": 接着说".to_owned()),
            JsonFrag::Text("回复内容".to_owned()),
        ];
        strip_quote_header(&mut frags);
        assert_eq!(frags_text(&frags), "接着说回复内容");
    }

    #[test]
    fn 不以引用头开头时不动() {
        let mut frags = vec![
            JsonFrag::Text(": 正文".to_owned()),
            JsonFrag::Text("x".to_owned()),
        ];
        strip_quote_header(&mut frags);
        assert_eq!(frags_text(&frags), ": 正文x");
        // 首碎片是 @ 但第二个不是 ": " 开头
        let mut frags = vec![
            JsonFrag::At("@甲".to_owned()),
            JsonFrag::Text("你好".to_owned()),
        ];
        strip_quote_header(&mut frags);
        assert_eq!(frags_text(&frags), "@甲你好");
    }

    #[test]
    fn 解析at条目() {
        let value = json!({
            "at_list": [{
                "content": "有人在帖子里@了你",
                "fname": "csgo",
                "fid": "3056531",
                "title": "原帖标题",
                "thread_id": 100,
                "post_id": 200,
                "type": 3,
                "time": "1700000000",
                "replyer": {"id": 42, "name": "旧名", "name_show": "昵称", "portrait": "tb.1.42/x?settled=xxxx"},
                "quote_pid": 199,
                "quote_user": {"id": 8, "name": "楼主", "name_show": "楼主昵称", "portrait": "tb.1.8/y"},
                "thread_author_user": {"id": 8, "name": "楼主", "name_show": "楼主昵称", "portrait": "tb.1.8/y"},
                "new_floor_info": [
                    {"content": [frag_at("@你"), frag_text(": "), frag_text("首楼正文")]},
                    {"content": [frag_text("父楼层正文")]},
                    {"content": [frag_text("本层正文")]},
                ],
            }],
            "page": {"current_page": 1, "has_more": "1", "has_prev": 0},
        });
        let page = parse_ats(&value).unwrap();
        assert_eq!(page.current_page, 1);
        assert!(page.has_more);
        assert!(!page.has_prev);
        assert_eq!(page.items.len(), 1);
        let item = &page.items[0];
        assert_eq!(item.text, "有人在帖子里@了你");
        assert_eq!(item.thread.forum_id, 3056531);
        assert_eq!(item.thread.forum_name, "csgo");
        assert_eq!(item.thread.thread_id, 100);
        assert_eq!(item.thread.title, "原帖标题");
        assert_eq!(item.post_id, 200);
        assert_eq!(item.user.nick_name, "昵称");
        assert_eq!(item.user.portrait, "tb.1.42/x");
        // type 原值透传（3 = 楼中楼，aiotieba ContentType）
        assert_eq!(item.kind, 3);
        assert_eq!(item.create_time, 1_700_000_000);
        // new_floor_info 取第 0 层为帖子首楼、倒数第 2 层为父楼层
        let thread = item.quote_thread.as_ref().unwrap();
        assert_eq!(thread.thread_id, 100);
        assert_eq!(thread.text, "首楼正文");
        let post = item.quote_post.as_ref().unwrap();
        assert_eq!(post.post_id, 199);
        assert_eq!(post.text, "父楼层正文");
        assert_eq!(post.user.as_ref().unwrap().nick_name, "楼主昵称");
    }

    #[test]
    fn 层数不足时不带引用() {
        let value = json!({
            "at_list": [{"content": "x", "thread_id": 1, "new_floor_info": [{"content": [frag_text("只有一层")]}]}],
            "page": {"current_page": 1}
        });
        let page = parse_ats(&value).unwrap();
        let item = &page.items[0];
        assert!(item.quote_post.is_none());
        // Thread_at：new_floor_info 非空即取首层
        assert_eq!(item.quote_thread.as_ref().unwrap().text, "只有一层");
        // title 缺失为空
        assert!(item.thread.title.is_empty());
    }

    #[test]
    fn at_list为空串时按空页() {
        let page = parse_ats(&json!({"at_list": "", "page": {"current_page": "2", "has_more": 0}}))
            .expect("空串列表应按空页");
        assert!(page.items.is_empty());
        assert_eq!(page.current_page, 2);
        assert!(!page.has_more);
    }

    #[test]
    fn 认不出的响应形态是异常而不是空页() {
        // 既没有 at_list 也没有 page：风控页 / 登录过期后的其他形态，不能当成「没有消息」
        assert!(matches!(parse_ats(&json!({})), Err(TiebaError::Decode(_))));
        assert!(matches!(
            parse_ats(&json!({"error": {"errno": 1, "errmsg": "x"}})),
            Err(TiebaError::Decode(_))
        ));
        // 只有 page（没有 at_list 键）是正常的空页形态
        assert!(parse_ats(&json!({"page": {"current_page": 1}})).is_ok());
    }
}
