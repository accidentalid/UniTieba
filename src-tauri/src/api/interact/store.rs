//! 帖子收藏 / 取消收藏 / 收藏列表（App 表单通道）。
//!
//! - 收藏 `/c/c/post/addstore`：`data` 为 JSON 数组 `[{tid,pid,status:1}]`，
//!   Oolong `ThreadRemoteDataSource::addStore` 与 TiebaDesktop `store_thread` 两处一致
//!   （键序取 Oolong 原样：pid / status / tid；服务端按 JSON 解析，与键序无关）。
//!   不带 `tbs`（两处参考都没带）。
//! - 取消收藏 `/c/c/post/rmstore`（Oolong `removeStore`）：字段 `tid` + `fid`
//!   （无则按 Oolong 收藏页行为传字面 `"null"`）+ `user_id` + `tbs`。
//!   TiebaDesktop 的 `cancel_store_thread` 用的是 web 主机 `/mo/q/post_rmstore`
//!   （仅 tid + pid，`_client_version="12.64.0"`、`subapp_type=newwise`），
//!   与本项目 App 表单通道主机不符且不带凭据字段，故取 Oolong 版并在注释说明。
//! - 收藏列表 `/c/f/post/threadstore`：`offset` / `rn` 分页；
//!   TiebaDesktop `thread_store` 带 BDUSS / stoken，Oolong `threadStore` 另带 `user_id`，
//!   字段取并集。响应解析照 Oolong `ThreadStoreResponse`，错误形态为嵌套 `error.errno`。
//!
//! 凭据（BDUSS / stoken）按 App 表单通道约定放进表单（`Session::cred_form`）。

use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{
    StoredThread, StoredThreadAuthor, StoredThreadsPage, WriteResult, check_nested_error, need_num,
    opt_num, opt_str, send_app_signed, truthy,
};

const ADD_PATH: &str = "/c/c/post/addstore";
const RM_PATH: &str = "/c/c/post/rmstore";
const LIST_PATH: &str = "/c/f/post/threadstore";

/// 收藏列表一页的条数上限（对照 Oolong `STORE_PAGE_SIZE`）。
pub const STORE_PAGE_SIZE: u32 = 20;

/// 收藏帖子（需登录态）。
pub async fn store_thread(
    client: &ApiClient,
    session: &Session,
    thread_id: i64,
    post_id: i64,
) -> Result<WriteResult, TiebaError> {
    let form = build_store_form(session, thread_id, post_id)?;
    send_app_signed(client, ADD_PATH, &form).await?;
    Ok(WriteResult {})
}

/// 取消收藏帖子（需登录态）。`forum_id` 为帖子所属吧 id；不知道时传 `None`，
/// 参考库（Oolong 收藏页）此时按字面 `"null"` 发送。
pub async fn unstore_thread(
    client: &ApiClient,
    session: &Session,
    thread_id: i64,
    forum_id: Option<i64>,
) -> Result<WriteResult, TiebaError> {
    let form = build_unstore_form(session, thread_id, forum_id)?;
    send_app_signed(client, RM_PATH, &form).await?;
    Ok(WriteResult {})
}

/// 拉取收藏列表一页（需登录态）。`offset` 从 0 起，`rn` 为页大小
/// （参考库固定 20，见 [`STORE_PAGE_SIZE`]）。
pub async fn get_stored_threads(
    client: &ApiClient,
    session: &Session,
    offset: u32,
    page_size: u32,
) -> Result<StoredThreadsPage, TiebaError> {
    let form = build_list_form(session, offset, page_size)?;
    let value = send_app_signed(client, LIST_PATH, &form).await?;
    check_nested_error(&value)?;
    parse_stored_threads(&value)
}

/// `data` 字段的 JSON 数组（对照 Oolong addStore 的模板字符串原样）。
pub(crate) fn store_data_json(thread_id: i64, post_id: i64) -> String {
    format!("[{{\"pid\":\"{post_id}\",\"status\":1,\"tid\":\"{thread_id}\"}}]")
}

/// 构造收藏表单（纯函数）。`_client_type` / `_client_version` / `sign` 由通道补上。
pub(crate) fn build_store_form(
    session: &Session,
    thread_id: i64,
    post_id: i64,
) -> Result<Vec<(String, String)>, TiebaError> {
    validate_ids(thread_id, post_id)?;
    let mut form = session.cred_form();
    form.push(("data".to_owned(), store_data_json(thread_id, post_id)));
    Ok(form)
}

/// 构造取消收藏表单（纯函数）：tid + fid（"null" 字面量）+ user_id + tbs。
pub(crate) fn build_unstore_form(
    session: &Session,
    thread_id: i64,
    forum_id: Option<i64>,
) -> Result<Vec<(String, String)>, TiebaError> {
    if thread_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "thread_id 必须为正数: {thread_id}"
        )));
    }
    let mut form = session.cred_form();
    form.push(("tid".to_owned(), thread_id.to_string()));
    form.push((
        "fid".to_owned(),
        forum_id.map_or_else(|| "null".to_owned(), |fid| fid.to_string()),
    ));
    if let Some(uid) = session.uid_str() {
        form.push(("user_id".to_owned(), uid));
    }
    form.extend(session.tbs_form());
    Ok(form)
}

/// 构造收藏列表表单（纯函数）：BDUSS / stoken + offset + rn + user_id。
pub(crate) fn build_list_form(
    session: &Session,
    offset: u32,
    page_size: u32,
) -> Result<Vec<(String, String)>, TiebaError> {
    if page_size == 0 || page_size > 100 {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 1..=100 内: {page_size}"
        )));
    }
    let mut form = session.cred_form();
    form.push(("offset".to_owned(), offset.to_string()));
    form.push(("rn".to_owned(), page_size.to_string()));
    if let Some(uid) = session.uid_str() {
        form.push(("user_id".to_owned(), uid));
    }
    Ok(form)
}

fn validate_ids(thread_id: i64, post_id: i64) -> Result<(), TiebaError> {
    if thread_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "thread_id 必须为正数: {thread_id}"
        )));
    }
    if post_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "post_id 必须为正数: {post_id}"
        )));
    }
    Ok(())
}

/// 解析收藏列表响应（纯函数），字段对照 Oolong `ThreadStoreResponse.StoredThread`。
/// `store_thread` 缺失时为空页。
pub(crate) fn parse_stored_threads(value: &Value) -> Result<StoredThreadsPage, TiebaError> {
    let mut items = Vec::new();
    if let Some(list) = value.get("store_thread").and_then(Value::as_array) {
        for item in list {
            items.push(parse_stored_thread(item)?);
        }
    }
    Ok(StoredThreadsPage { items })
}

/// 解析单个收藏条目（纯函数）。`thread_id` 为必需字段，其余可选。
fn parse_stored_thread(item: &Value) -> Result<StoredThread, TiebaError> {
    let thread_id = need_num(item, "thread_id")?;
    let author = item.get("author");
    let author = StoredThreadAuthor {
        uid: author
            .and_then(|author| opt_num(author, "lz_uid"))
            .unwrap_or(0),
        name: author
            .and_then(|author| opt_str(author, "name"))
            .unwrap_or_default()
            .to_owned(),
        name_show: author
            .and_then(|author| opt_str(author, "name_show"))
            .unwrap_or_default()
            .to_owned(),
        portrait: author
            .and_then(|author| opt_str(author, "user_portrait"))
            .unwrap_or_default()
            .to_owned(),
    };
    Ok(StoredThread {
        thread_id,
        title: opt_str(item, "title").unwrap_or_default().to_owned(),
        forum_name: opt_str(item, "forum_name").unwrap_or_default().to_owned(),
        author,
        is_deleted: truthy(item.get("is_deleted")),
        max_pid: opt_num(item, "max_pid").unwrap_or(0),
        mark_pid: opt_num(item, "mark_pid").unwrap_or(0),
        post_no: opt_num(item, "post_no").unwrap_or(0),
        new_post_count: opt_num(item, "count").unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                name: "tester".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        }
    }

    fn pairs(form: &[(String, String)]) -> Vec<(&str, &str)> {
        form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }

    #[test]
    fn data_json与参考库一致() {
        // Oolong addStore 的模板：[{"pid":"...","status":1,"tid":"..."}]
        assert_eq!(
            store_data_json(100, 200),
            r#"[{"pid":"200","status":1,"tid":"100"}]"#
        );
    }

    #[test]
    fn 收藏表单字段() {
        let form = build_store_form(&logged_session(), 100, 200).expect("form");
        let form = pairs(&form);
        assert!(form.contains(&("BDUSS", "FAKE_BDUSS_FOR_TEST")));
        assert!(form.contains(&("stoken", "FAKE_STOKEN_FOR_TEST")));
        assert!(form.contains(&("data", r#"[{"pid":"200","status":1,"tid":"100"}]"#)));
        // addstore 不带 tbs（两处参考都没带）
        assert!(form.iter().all(|(k, _)| *k != "tbs"));
    }

    #[test]
    fn 取消收藏表单字段() {
        let form = build_unstore_form(&logged_session(), 100, Some(7)).expect("form");
        let form = pairs(&form);
        assert!(form.contains(&("tid", "100")));
        assert!(form.contains(&("fid", "7")));
        assert!(form.contains(&("user_id", "42")));
        assert!(form.contains(&("tbs", "FAKE_TBS_FOR_TEST")));

        // 不知道 fid 时按 Oolong 收藏页行为发字面 "null"
        let form = build_unstore_form(&logged_session(), 100, None).expect("form");
        assert!(pairs(&form).contains(&("fid", "null")));
    }

    #[test]
    fn 收藏列表表单字段() {
        let form = build_list_form(&logged_session(), 40, 20).expect("form");
        let form = pairs(&form);
        assert!(form.contains(&("offset", "40")));
        assert!(form.contains(&("rn", "20")));
        assert!(form.contains(&("user_id", "42")));
        assert!(form.contains(&("BDUSS", "FAKE_BDUSS_FOR_TEST")));
        // 列表不带 tbs（Oolong threadStore 不带）
        assert!(form.iter().all(|(k, _)| *k != "tbs"));
        // 页大小越界被拒
        assert!(matches!(
            build_list_form(&logged_session(), 0, 0),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 非法id被拒绝() {
        let session = logged_session();
        assert!(matches!(
            build_store_form(&session, 0, 1),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_store_form(&session, 1, 0),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_unstore_form(&session, 0, None),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 解析收藏列表() {
        let value = json!({
            "error": {"errno": "0"},
            "store_thread": [
                {
                    "thread_id": "9001",
                    "title": "标题",
                    "forum_name": "csgo",
                    "author": {
                        "lz_uid": "42",
                        "name": "user",
                        "name_show": "昵称",
                        "user_portrait": "tb.1.abc"
                    },
                    "is_deleted": "0",
                    "max_pid": "8002",
                    "mark_pid": "8001",
                    "post_no": "55",
                    "count": "3"
                },
                {"thread_id": 9002}
            ]
        });
        let page = parse_stored_threads(&value).unwrap();
        assert_eq!(page.items.len(), 2);
        let first = &page.items[0];
        assert_eq!(first.thread_id, 9001);
        assert_eq!(first.title, "标题");
        assert_eq!(first.forum_name, "csgo");
        assert_eq!(first.author.uid, 42);
        assert_eq!(first.author.name_show, "昵称");
        assert_eq!(first.author.portrait, "tb.1.abc");
        assert!(!first.is_deleted);
        assert_eq!(first.max_pid, 8002);
        assert_eq!(first.mark_pid, 8001);
        assert_eq!(first.post_no, 55);
        assert_eq!(first.new_post_count, 3);
        // 可选字段缺失给默认值
        let second = &page.items[1];
        assert_eq!(second.thread_id, 9002);
        assert!(second.title.is_empty());
        assert_eq!(second.author.uid, 0);
    }

    #[test]
    fn 缺thread_id是响应异常且空列表() {
        let value = json!({"store_thread": [{"title": "无id"}]});
        assert!(matches!(
            parse_stored_threads(&value),
            Err(TiebaError::Decode(_))
        ));
        let empty = parse_stored_threads(&json!({"error": {"errno": "0"}})).unwrap();
        assert!(empty.items.is_empty());
    }

    #[test]
    fn 已删除标记() {
        let value = json!({"store_thread": [{"thread_id": 1, "is_deleted": "1"}]});
        let page = parse_stored_threads(&value).unwrap();
        assert!(page.items[0].is_deleted);
    }
}
