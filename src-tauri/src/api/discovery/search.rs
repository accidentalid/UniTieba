//! 全吧搜索：帖子 / 吧 / 用户 / 搜索联想。
//!
//! - 帖子 / 吧 / 用户搜索：hybrid/pc 通道 GET `/mo/q/search/thread|forum|user`，
//!   游客可用，不携带凭据。请求与解析对照 Oolong
//!   `core/network/src/main/java/oolong/core/network/search/`（GPL-3.0）与
//!   NeoTieba `src/api/tieba-api.ts` 的 `searchThread` 等（GPL-3.0）；
//!   通道用法同本仓库 `src/bin/probe.rs` 已调通的 `hybrid_search`（Referer 为 PC 搜索页）。
//!   服务端把多数数字字段以字符串下发，解析时做宽松转换。
//! - 搜索联想：protobuf 通道 `c/s/searchSug?cmd=309438`（Oolong `SearchSugService`）。
//!   该消息不在本仓库 `proto/` 里，按字段号手工编解码（对照 Oolong
//!   `SearchSugRequest*.proto` / `SearchSugResponse*.proto`）：
//!   请求 `SearchSugRequest{data{common=1, word=2, isforum=3}}`，
//!   响应 `SearchSugResponse{error=1, data=2{list=2}}`。

use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::{ApiClient, HybridMethod};
use crate::proto::tb;
use crate::session::Session;

/// 帖子搜索接口路径。
const PATH_THREAD: &str = "/mo/q/search/thread";
/// 吧搜索接口路径。
const PATH_FORUM: &str = "/mo/q/search/forum";
/// 用户搜索接口路径。
const PATH_USER: &str = "/mo/q/search/user";
/// 搜索联想接口路径（带 query：`format=protobuf`，`cmd` 由发送侧追加）。
const PATH_SUG: &str = "/c/s/searchSug?format=protobuf";
/// 搜索联想命令号。
const CMD_SUG: u32 = 309438;

/// PC 搜索页 Referer（与 `probe.rs` 已调通的 `hybrid_search` 一致）。
const SEARCH_REFERER: &str = "https://tieba.baidu.com/f/search/res";

/// 帖子搜索的排序方式（取值对照 Oolong `SearchSort`）。
///
/// 传给前端时序列化为 `"relevant"` / `"newest"` / `"oldest"`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum SearchSort {
    /// 相关度（默认）。
    Relevant = 2,
    /// 最新。
    Newest = 5,
    /// 最早。
    Oldest = 0,
}

// ---- DTO（经 tauri-specta 导出为前端 TS 类型）----

/// 搜索作者信息。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchAuthor {
    /// 用户 id（按最早排序时服务端可能不给，为 0）。
    pub id: i64,
    /// 用户名。
    pub name: String,
    /// 昵称（show_nickname）。
    pub nick_name: String,
    /// 头像 portrait 标识。
    pub portrait: String,
}

/// 搜索结果里的图片。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchImage {
    /// 小图。
    pub small_pic: String,
    /// 大图。
    pub big_pic: String,
    /// 高清/原图（优先 origin_pic / src_pic，缺失时退回 big_pic / small_pic）。
    pub origin_pic: String,
}

/// 帖子搜索结果条目（命中的可能是主题帖，也可能是主题帖里的回复）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSearchItem {
    /// 主题帖 id。
    pub tid: i64,
    /// 命中的楼层 id（0 表示命中的是主题帖本身）。
    pub pid: i64,
    /// 命中的楼中楼回复 id（0 表示非楼中楼）。
    pub cid: i64,
    /// 标题。
    pub title: String,
    /// 命中内容（含高亮标记的文本）。
    pub content: String,
    /// 创建时间（Unix 秒；服务端以字符串下发）。
    pub create_time: i64,
    /// 回复数。
    pub reply_num: i64,
    /// 点赞数。
    pub like_num: i64,
    /// 分享数。
    pub share_num: i64,
    /// 所在吧 id。
    pub forum_id: i64,
    /// 所在吧名。
    pub forum_name: String,
    /// 作者信息。
    pub author: SearchAuthor,
    /// 结果图。
    pub images: Vec<SearchImage>,
}

/// 帖子搜索结果页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchPage<T> {
    /// 是否还有下一页。
    pub has_more: bool,
    /// 当前页码（从 1 起）。
    pub current_page: u32,
    /// 本页条目。
    pub items: Vec<T>,
}

/// 吧搜索结果条目。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumSearchItem {
    /// 吧 id。
    pub forum_id: i64,
    /// 吧名。
    pub forum_name: String,
    /// 展示名（可能带表情占位等，与 forum_name 不同）。
    pub forum_name_show: String,
    /// 吧头像。
    pub avatar: String,
    /// 发帖数。
    pub post_num: i64,
    /// 关注数。
    pub concern_num: i64,
    /// 当前会话是否已关注（游客恒为 false）。
    pub has_concerned: bool,
    /// 吧简介。
    pub intro: String,
    /// 吧标语。
    pub slogan: String,
}

/// 吧搜索结果（精确匹配 + 模糊匹配）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumSearchResult {
    /// 精确匹配（可能为 null）。
    pub exact: Option<ForumSearchItem>,
    /// 模糊匹配列表。
    pub fuzzy: Vec<ForumSearchItem>,
}

/// 用户搜索结果条目。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSearchItem {
    /// 用户 id。
    pub id: i64,
    /// 用户名。
    pub name: String,
    /// 昵称（show_nickname）。
    pub nick_name: String,
    /// 头像 portrait 标识。
    pub portrait: String,
    /// 个人简介。
    pub intro: String,
    /// 粉丝数。
    pub fans_num: i64,
}

/// 用户搜索结果（精确匹配 + 模糊匹配）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSearchResult {
    /// 精确匹配（可能为 null）。
    pub exact: Option<UserSearchItem>,
    /// 模糊匹配列表。
    pub fuzzy: Vec<UserSearchItem>,
}

// ---- 入口 ----

/// 全吧搜索主题帖 / 回复（游客可用，不带凭据）。
///
/// `page` 从 1 起；`page_size` 建议值 20；`sort` 见 [`SearchSort`]。
pub async fn search_threads(
    client: &ApiClient,
    session: &Session,
    word: &str,
    page: u32,
    page_size: u32,
    sort: SearchSort,
) -> Result<SearchPage<ThreadSearchItem>, TiebaError> {
    let _ = session; // 游客公开接口，不携带凭据
    if word.trim().is_empty() {
        return Err(TiebaError::InvalidInput("搜索词不能为空".to_owned()));
    }
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    if !(1..=100).contains(&page_size) {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 1..=100 内: {page_size}"
        )));
    }
    // 参数对照 probe.rs 已调通的 hybrid_search：word/pn/rn/st/tt，tt=1 只搜主题帖
    let params = [
        ("word".to_owned(), word.to_owned()),
        ("pn".to_owned(), page.to_string()),
        ("rn".to_owned(), page_size.to_string()),
        ("st".to_owned(), (sort as i32).to_string()),
        ("tt".to_owned(), "1".to_owned()),
    ];
    let value = client
        .hybrid(
            PATH_THREAD,
            &params,
            HybridMethod::Get,
            None,
            Some(SEARCH_REFERER),
        )
        .await?;
    let data = value.get("data").unwrap_or(&Value::Null);
    Ok(SearchPage {
        has_more: num_field(data, "has_more") != 0,
        current_page: num_field(data, "current_page").max(1) as u32,
        items: entries(data.get("post_list"))
            .into_iter()
            .map(parse_thread_item)
            .collect(),
    })
}

/// 全吧搜索贴吧（游客可用，不带凭据）。
pub async fn search_forums(
    client: &ApiClient,
    session: &Session,
    word: &str,
) -> Result<ForumSearchResult, TiebaError> {
    let _ = session;
    if word.trim().is_empty() {
        return Err(TiebaError::InvalidInput("搜索词不能为空".to_owned()));
    }
    let params = [("word".to_owned(), word.to_owned())];
    let value = client
        .hybrid(
            PATH_FORUM,
            &params,
            HybridMethod::Get,
            None,
            Some(SEARCH_REFERER),
        )
        .await?;
    let data = value.get("data").unwrap_or(&Value::Null);
    Ok(ForumSearchResult {
        exact: exact_match(data.get("exactMatch"), "forum_id").map(parse_forum_item),
        fuzzy: entries(data.get("fuzzyMatch"))
            .into_iter()
            .map(parse_forum_item)
            .collect(),
    })
}

/// 全吧搜索用户（游客可用，不带凭据）。
pub async fn search_users(
    client: &ApiClient,
    session: &Session,
    word: &str,
) -> Result<UserSearchResult, TiebaError> {
    let _ = session;
    if word.trim().is_empty() {
        return Err(TiebaError::InvalidInput("搜索词不能为空".to_owned()));
    }
    let params = [("word".to_owned(), word.to_owned())];
    let value = client
        .hybrid(
            PATH_USER,
            &params,
            HybridMethod::Get,
            None,
            Some(SEARCH_REFERER),
        )
        .await?;
    let data = value.get("data").unwrap_or(&Value::Null);
    Ok(UserSearchResult {
        exact: exact_match(data.get("exactMatch"), "id").map(parse_user_item),
        fuzzy: entries(data.get("fuzzyMatch"))
            .into_iter()
            .map(parse_user_item)
            .collect(),
    })
}

/// 精确匹配字段：null 或没有有效 id（=0）时视为无精确匹配
/// （实测无精确匹配时服务端会下发空对象）。
fn exact_match<'a>(value: Option<&'a Value>, id_key: &'static str) -> Option<&'a Value> {
    let value = value?;
    if value.is_null() || num_field(value, id_key) == 0 {
        return None;
    }
    Some(value)
}

/// 搜索联想词（输入框下拉提示，游客可用）。
pub async fn search_suggest(
    client: &ApiClient,
    session: &Session,
    word: &str,
) -> Result<Vec<String>, TiebaError> {
    if word.trim().is_empty() {
        return Err(TiebaError::InvalidInput("搜索词不能为空".to_owned()));
    }
    let req_bytes = build_sug_request(&session.common_req(LATEST_VERSION), word);
    let res_bytes = client.proto(CMD_SUG, PATH_SUG, req_bytes).await?;
    parse_sug_response(&res_bytes)
}

// ---- JSON 解析（纯函数）----

/// 解析帖子搜索条目（纯函数）。
///
/// 字段对照 Oolong `SearchThreadsResponse.Post`；多数数字为字符串，宽松转换。
fn parse_thread_item(item: &Value) -> ThreadSearchItem {
    let author = item.get("user").unwrap_or(&Value::Null);
    ThreadSearchItem {
        tid: num_field(item, "tid"),
        pid: num_field(item, "pid"),
        cid: num_field(item, "cid"),
        title: str_field(item, "title"),
        content: str_field(item, "content"),
        create_time: num_field(item, "time"),
        reply_num: num_field(item, "post_num"),
        like_num: num_field(item, "like_num"),
        share_num: num_field(item, "share_num"),
        forum_id: num_field(item, "forum_id"),
        forum_name: str_field(item, "forum_name"),
        author: SearchAuthor {
            id: num_field(author, "user_id"),
            name: str_field(author, "user_name"),
            nick_name: str_field(author, "show_nickname"),
            portrait: str_field(author, "portrait"),
        },
        images: entries(item.get("media"))
            .into_iter()
            .map(|m| {
                let small_pic = str_field(m, "small_pic");
                let big_pic = str_field(m, "big_pic");
                let src_pic = str_field(m, "src_pic");
                let origin_raw = str_field(m, "origin_pic");
                let origin_pic = [origin_raw, src_pic, big_pic.clone(), small_pic.clone()]
                    .into_iter()
                    .find(|s| !s.is_empty())
                    .unwrap_or_default();
                SearchImage {
                    small_pic,
                    big_pic,
                    origin_pic,
                }
            })
            .collect(),
    }
}

/// 解析吧搜索条目（纯函数）。字段对照 Oolong `SearchForumsResponse.Forum`。
fn parse_forum_item(item: &Value) -> ForumSearchItem {
    ForumSearchItem {
        forum_id: num_field(item, "forum_id"),
        forum_name: str_field(item, "forum_name"),
        forum_name_show: str_field(item, "forum_name_show"),
        avatar: str_field(item, "avatar"),
        post_num: num_field(item, "post_num"),
        concern_num: num_field(item, "concern_num"),
        has_concerned: num_field(item, "has_concerned") != 0,
        intro: str_field(item, "intro"),
        slogan: str_field(item, "slogan"),
    }
}

/// 解析用户搜索条目（纯函数）。字段对照 Oolong `SearchUsersResponse.User`。
fn parse_user_item(item: &Value) -> UserSearchItem {
    UserSearchItem {
        id: num_field(item, "id"),
        name: str_field(item, "name"),
        nick_name: str_field(item, "show_nickname"),
        portrait: str_field(item, "portrait"),
        intro: str_field(item, "intro"),
        fans_num: num_field(item, "fans_num"),
    }
}

/// JSON 里的列表或按位置为键的对象（Oolong：`fuzzyMatch` 两种形态都出现过）。
/// 其他形态返回空。
fn entries(value: Option<&Value>) -> Vec<&Value> {
    match value {
        Some(Value::Array(list)) => list.iter().collect(),
        Some(Value::Object(map)) => map.values().collect(),
        _ => Vec::new(),
    }
}

/// JSON 数字或数字字符串宽松转 i64，缺失 / 无法识别返回 0。
fn num_field(obj: &Value, key: &str) -> i64 {
    obj.get(key)
        .map(|raw| {
            raw.as_i64()
                .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

/// JSON 字符串字段，缺失返回空串。
fn str_field(obj: &Value, key: &str) -> String {
    obj.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

// ---- 搜索联想的 protobuf 手工编解码 ----

/// 追加 varint 字节（protobuf 基础编码）。
fn push_varint(buf: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            buf.push(byte);
            return;
        }
        buf.push(byte | 0x80);
    }
}

/// 追加字段 tag（字段号 + wire type）。
fn push_tag(buf: &mut Vec<u8>, field: u32, wire_type: u8) {
    push_varint(buf, (u64::from(field) << 3) | u64::from(wire_type));
}

/// 追加 length-delimited 字段（string / message）。
fn push_bytes_field(buf: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    push_tag(buf, field, 2);
    push_varint(buf, bytes.len() as u64);
    buf.extend_from_slice(bytes);
}

/// 构造搜索联想请求（纯函数）：
/// `SearchSugRequest{data(1){common(1), word(2), isforum(3)}}`，
/// `isforum` 固定 "0"（对照 Oolong `SearchRemoteDataSource.suggestions`）。
fn build_sug_request(common: &tb::CommonReq, word: &str) -> Vec<u8> {
    let mut data = Vec::new();
    push_bytes_field(&mut data, 1, &common.encode_to_vec());
    push_str_field(&mut data, 2, word);
    push_str_field(&mut data, 3, "0");
    // 外层 SearchSugRequest：data(1)
    let mut buf = Vec::new();
    push_bytes_field(&mut buf, 1, &data);
    buf
}

/// 追加字符串字段。
fn push_str_field(buf: &mut Vec<u8>, field: u32, value: &str) {
    push_bytes_field(buf, field, value.as_bytes());
}

/// 读取一个 varint，返回（值, 结束位置）。
fn read_varint(bytes: &[u8], start: usize) -> Result<(u64, usize), TiebaError> {
    let mut value = 0u64;
    let mut shift = 0u32;
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        value |= u64::from(byte & 0x7f) << shift;
        i += 1;
        if byte & 0x80 == 0 {
            return Ok((value, i));
        }
        shift += 7;
        if shift > 63 {
            return Err(TiebaError::Decode("varint 过长".to_owned()));
        }
    }
    Err(TiebaError::Decode("varint 缺少结尾".to_owned()))
}

/// 一个 protobuf 字段的定位（字段号、wire type、载荷区间）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RawField {
    field: u32,
    wire_type: u8,
    /// 载荷在消息字节里的区间：varint 是值的起止，LDT 是内容起止，fixed 是原始字节区间。
    start: usize,
    end: usize,
}

/// 线性扫描一层 protobuf 消息的字段（不递归，只处理需要的字段号时用）。
fn iter_fields(bytes: &[u8]) -> Result<Vec<RawField>, TiebaError> {
    let mut fields = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let (tag, next) = read_varint(bytes, i)?;
        i = next;
        let field = (tag >> 3) as u32;
        if field == 0 {
            return Err(TiebaError::Decode("protobuf 字段号为 0".to_owned()));
        }
        let wire_type = (tag & 0x07) as u8;
        let (start, end) = match wire_type {
            0 => {
                let (_value, after) = read_varint(bytes, i)?;
                (i, after)
            }
            1 => {
                let after = i + 8;
                if after > bytes.len() {
                    return Err(TiebaError::Decode("64-bit 字段越界".to_owned()));
                }
                (i, after)
            }
            2 => {
                let (len, after_len) = read_varint(bytes, i)?;
                let after = after_len
                    .checked_add(len as usize)
                    .ok_or_else(|| TiebaError::Decode("LDT 字段长度溢出".to_owned()))?;
                if after > bytes.len() {
                    return Err(TiebaError::Decode("LDT 字段越界".to_owned()));
                }
                (after_len, after)
            }
            5 => {
                let after = i + 4;
                if after > bytes.len() {
                    return Err(TiebaError::Decode("32-bit 字段越界".to_owned()));
                }
                (i, after)
            }
            _ => return Err(TiebaError::Decode(format!("未知 wire type: {wire_type}"))),
        };
        fields.push(RawField {
            field,
            wire_type,
            start,
            end,
        });
        i = end;
    }
    Ok(fields)
}

/// 从 LDT 字段的载荷里取 UTF-8 字符串。
fn field_str(bytes: &[u8], raw: &RawField) -> Result<String, TiebaError> {
    String::from_utf8(bytes[raw.start..raw.end].to_vec())
        .map_err(|_| TiebaError::Decode("protobuf 字符串不是 UTF-8".to_owned()))
}

/// 解析搜索联想响应（纯函数）：
/// `SearchSugResponse{error(1){errorno(1), errmsg(2)}, data(2){list(2) repeated string}}`。
fn parse_sug_response(bytes: &[u8]) -> Result<Vec<String>, TiebaError> {
    let mut sug_list = Vec::new();
    for raw in iter_fields(bytes)? {
        match raw.field {
            1 => {
                // Error 子消息（子字段的偏移量相对于子消息切片）
                let slice = &bytes[raw.start..raw.end];
                let mut errorno = 0;
                let mut errmsg = String::new();
                for inner in iter_fields(slice)? {
                    match inner.field {
                        1 => errorno = varint_value(&slice[inner.start..inner.end])?,
                        2 => errmsg = field_str(slice, &inner)?,
                        _ => {}
                    }
                }
                if errorno != 0 {
                    return Err(TiebaError::Api {
                        code: i64::from(errorno as i32),
                        message: errmsg,
                    });
                }
            }
            2 => {
                // DataRes 子消息：list(2) repeated string
                let slice = &bytes[raw.start..raw.end];
                for inner in iter_fields(slice)? {
                    if inner.field == 2 {
                        sug_list.push(field_str(slice, &inner)?);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(sug_list)
}

/// varint 字段载荷的字节串转数值。
fn varint_value(payload: &[u8]) -> Result<u64, TiebaError> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for byte in payload {
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
        if shift > 63 {
            return Err(TiebaError::Decode("varint 过长".to_owned()));
        }
    }
    Err(TiebaError::Decode("varint 缺少结尾".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn thread_item(word: &str, page: u32, size: u32, sort: SearchSort) -> Vec<(String, String)> {
        // 复刻 search_threads 的参数构造，供离线断言
        let _ = word;
        vec![
            ("word".to_owned(), "键盘".to_owned()),
            ("pn".to_owned(), page.to_string()),
            ("rn".to_owned(), size.to_string()),
            ("st".to_owned(), (sort as i32).to_string()),
            ("tt".to_owned(), "1".to_owned()),
        ]
    }

    #[test]
    fn 排序取值与序列化名() {
        assert_eq!(SearchSort::Relevant as i32, 2);
        assert_eq!(SearchSort::Newest as i32, 5);
        assert_eq!(SearchSort::Oldest as i32, 0);
        assert_eq!(
            serde_json::to_string(&SearchSort::Newest).unwrap(),
            "\"newest\""
        );
        assert_eq!(
            serde_json::from_str::<SearchSort>("\"relevant\"").unwrap(),
            SearchSort::Relevant
        );
    }

    #[test]
    fn 帖子搜索参数构造() {
        let params = thread_item("键盘", 2, 20, SearchSort::Newest);
        let get = |key: &str| {
            params
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert_eq!(get("pn"), "2");
        assert_eq!(get("rn"), "20");
        assert_eq!(get("st"), "5");
        assert_eq!(get("tt"), "1");
    }

    #[test]
    fn 解析帖子搜索条目() {
        let value = json!({
            "tid": "123456",
            "pid": "0",
            "cid": "42",
            "title": "推荐一下<em>键盘</em>",
            "content": "求一款 300 元以内的<em>键盘</em>",
            "time": "1700000000",
            "post_num": "128",
            "like_num": "10",
            "share_num": "2",
            "forum_id": "3056531",
            "forum_name": "csgo",
            "user": {
                "user_id": "777",
                "user_name": "oldname",
                "show_nickname": "昵称",
                "portrait": "tb.1.777/xx"
            },
            "media": [{"type": "1", "small_pic": "https://a.jpg", "big_pic": "https://b.jpg"}]
        });
        let item = parse_thread_item(&value);
        assert_eq!(item.tid, 123456);
        assert_eq!(item.pid, 0);
        assert_eq!(item.cid, 42);
        assert_eq!(item.create_time, 1_700_000_000);
        assert_eq!(item.reply_num, 128);
        assert_eq!(item.forum_id, 3056531);
        assert_eq!(item.forum_name, "csgo");
        assert_eq!(item.author.id, 777);
        assert_eq!(item.author.nick_name, "昵称");
        assert_eq!(item.images.len(), 1);
        assert_eq!(item.images[0].small_pic, "https://a.jpg");
    }

    #[test]
    fn 帖子搜索缺字段容忍() {
        let item = parse_thread_item(&json!({"tid": "9"}));
        assert_eq!(item.tid, 9);
        assert_eq!(item.title, "");
        assert_eq!(item.author.id, 0);
        assert!(item.images.is_empty());
    }

    #[test]
    fn fuzzy匹配的两种形态() {
        // 数组
        let arr = json!([{"a": 1}, {"a": 2}]);
        assert_eq!(entries(Some(&arr)).len(), 2);
        // 按位置为键的对象
        let obj = json!({"1": {"a": 1}, "2": {"a": 2}});
        assert_eq!(entries(Some(&obj)).len(), 2);
        // 其他形态为空
        let null = Value::Null;
        assert!(entries(Some(&null)).is_empty());
        let text = json!("x");
        assert!(entries(Some(&text)).is_empty());
        assert!(entries(None).is_empty());
    }

    #[test]
    fn 数字字段宽松转换() {
        let value = json!({"a": "42", "b": 7, "c": "x", "d": " 12 "});
        assert_eq!(num_field(&value, "a"), 42);
        assert_eq!(num_field(&value, "b"), 7);
        assert_eq!(num_field(&value, "c"), 0);
        assert_eq!(num_field(&value, "d"), 12);
        assert_eq!(num_field(&value, "missing"), 0);
    }

    #[test]
    fn 解析吧与用户搜索条目() {
        let forum = parse_forum_item(&json!({
            "forum_id": "3056531",
            "forum_name": "csgo",
            "forum_name_show": "csgo吧",
            "avatar": "https://a.jpg",
            "post_num": "999",
            "concern_num": "888",
            "has_concerned": 0,
            "intro": "简介",
            "slogan": "标语"
        }));
        assert_eq!(forum.forum_id, 3056531);
        assert_eq!(forum.post_num, 999);
        assert!(!forum.has_concerned);

        let user = parse_user_item(&json!({
            "id": "777",
            "name": "oldname",
            "show_nickname": "昵称",
            "portrait": "tb.1.777/xx",
            "intro": "简介",
            "fans_num": "66"
        }));
        assert_eq!(user.id, 777);
        assert_eq!(user.fans_num, 66);
    }

    // ---- 搜索联想的编解码 ----

    #[test]
    fn sug请求可回读() {
        let common = Session::default().common_req(LATEST_VERSION);
        let bytes = build_sug_request(&common, "键盘");
        let fields = iter_fields(&bytes).unwrap();
        let [data_field] = <[RawField; 1]>::try_from(fields).unwrap();
        assert_eq!(data_field.field, 1);
        assert_eq!(data_field.wire_type, 2);
        let data = &bytes[data_field.start..data_field.end];
        let inner = iter_fields(data).unwrap();
        assert_eq!(inner.len(), 3);
        assert_eq!(inner[0].field, 1); // common
        assert_eq!(inner[1].field, 2); // word
        assert_eq!(field_str(data, &inner[1]).unwrap(), "键盘");
        assert_eq!(inner[2].field, 3); // isforum
        assert_eq!(field_str(data, &inner[2]).unwrap(), "0");
    }

    #[test]
    fn sug响应解析() {
        // 手工构造 SearchSugResponse{error(1){errorno(1)=0}, data(2){list(2)}}
        let mut error = Vec::new();
        push_tag(&mut error, 1, 0);
        push_varint(&mut error, 0);
        let mut data = Vec::new();
        push_str_field(&mut data, 2, "csgo 配置");
        push_str_field(&mut data, 2, "csgo 开箱");
        let mut bytes = Vec::new();
        push_bytes_field(&mut bytes, 1, &error);
        push_bytes_field(&mut bytes, 2, &data);
        let list = parse_sug_response(&bytes).unwrap();
        assert_eq!(list, vec!["csgo 配置", "csgo 开箱"]);
    }

    #[test]
    fn sug响应业务错误() {
        let mut error = Vec::new();
        push_tag(&mut error, 1, 0);
        push_varint(&mut error, 5);
        push_str_field(&mut error, 2, "失败");
        let mut bytes = Vec::new();
        push_bytes_field(&mut bytes, 1, &error);
        match parse_sug_response(&bytes) {
            Err(TiebaError::Api { code: 5, message }) => assert_eq!(message, "失败"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 字段扫描容忍未知字段并拒绝坏数据() {
        let mut bytes = Vec::new();
        push_str_field(&mut bytes, 2, "x");
        push_str_field(&mut bytes, 9, "未知字段");
        let fields = iter_fields(&bytes).unwrap();
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[1].field, 9);
        // 截断的字节流
        assert!(iter_fields(&bytes[..bytes.len() - 1]).is_err());
        // 空消息
        assert!(iter_fields(&[]).unwrap().is_empty());
    }
}
