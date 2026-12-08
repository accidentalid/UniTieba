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
/// `only_thread_author` 为 true 时只看楼主；
/// `anchor_pid` 给了某一层的 pid 时按楼层定位，返回那一层所在的页（此时 `page` 不参与）。
#[tauri::command]
#[specta::specta]
#[allow(clippy::too_many_arguments)] // 与 api::thread_detail::posts::get_posts 的参数一一对应
pub async fn get_posts(
    state: State<'_, AppState>,
    tid: i64,
    page: u32,
    page_size: u32,
    sort: PostSort,
    only_thread_author: bool,
    with_comments: bool,
    anchor_pid: Option<i64>,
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
            anchor_pid,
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
