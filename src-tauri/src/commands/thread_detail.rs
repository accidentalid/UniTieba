//! 帖子阅读链路的命令：帖子详情（楼层列表）与楼中楼。

use tauri::State;

use super::call;
use crate::AppState;
use crate::api::thread_detail::comments::{self, CommentPage, CommentSort};
use crate::api::thread_detail::posts::{self, PostSort, ThreadDetail};
use crate::error::ErrorPayload;

/// 取帖子详情（楼层列表）。
///
/// `page` 从 1 起；`with_comments` 为 true 时每层附带楼中楼预览；
/// `only_thread_author` 为 true 时只看楼主。
#[tauri::command]
#[specta::specta]
pub async fn get_posts(
    state: State<'_, AppState>,
    tid: i64,
    page: u32,
    page_size: u32,
    sort: PostSort,
    only_thread_author: bool,
    with_comments: bool,
) -> Result<ThreadDetail, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(posts::get_posts(
            client,
            session,
            tid,
            page,
            page_size,
            sort,
            only_thread_author,
            with_comments,
        ))
    })
    .await
}

/// 取楼中楼（某一层的回复列表）。
///
/// `page` 从 1 起；`is_comment` 为 true 时取楼层下的评论区（对照 aiotieba 的同名参数）。
#[tauri::command]
#[specta::specta]
pub async fn get_comments(
    state: State<'_, AppState>,
    tid: i64,
    pid: i64,
    page: u32,
    is_comment: bool,
    sort: CommentSort,
) -> Result<CommentPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(comments::get_comments(
            client, session, tid, pid, page, is_comment, sort,
        ))
    })
    .await
}
