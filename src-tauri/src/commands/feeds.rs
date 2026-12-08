//! 首页信息流的命令：推荐、热门、关注流、话题榜、热榜。

use tauri::State;

use super::call;
use crate::AppState;
use crate::api::feeds::FeedPage;
use crate::api::feeds::bang::{self, BangForum};
use crate::api::feeds::hot::{self, HotFeedPage, TAB_ALL};
use crate::api::feeds::personalized;
use crate::api::feeds::topic_list::{self, TopicItem};
use crate::api::feeds::userlike::{self, UserLikePage};
use crate::error::ErrorPayload;

/// 取首页「推荐」流。`page` 从 1 起；下拉刷新时 `refresh` 传 true。需要登录态才有内容。
#[tauri::command]
#[specta::specta]
pub async fn get_personalized(
    state: State<'_, AppState>,
    page: u32,
    refresh: bool,
) -> Result<FeedPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(personalized::get_personalized(
            client, session, page, refresh,
        ))
    })
    .await
}

/// 取首页「热门」流。`tab_code` 为频道代码，传 null 表示全部（`all`）。
#[tauri::command]
#[specta::specta]
pub async fn get_hot_threads(
    state: State<'_, AppState>,
    tab_code: Option<String>,
) -> Result<HotFeedPage, ErrorPayload> {
    let tab_code = tab_code.unwrap_or_else(|| TAB_ALL.to_owned());
    call(&state, |client, session| {
        Box::pin(async move { hot::get_hot_threads(client, session, &tab_code).await })
    })
    .await
}

/// 取关注流（关注的人发的帖 / 回复的帖）。需要登录态。
///
/// 游标翻页：首页 `page_tag` 传空串、`last_request_unix` 传 0；
/// 之后原样带回上一页返回的 `page.pageTag` 与 `page.requestUnix`。
#[tauri::command]
#[specta::specta]
pub async fn get_userlike(
    state: State<'_, AppState>,
    page_tag: String,
    last_request_unix: i64,
) -> Result<UserLikePage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move {
            userlike::get_userlike(client, session, &page_tag, last_request_unix).await
        })
    })
    .await
}

/// 取热门话题榜。
#[tauri::command]
#[specta::specta]
pub async fn get_topic_list(state: State<'_, AppState>) -> Result<Vec<TopicItem>, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(topic_list::get_topic_list(client, session))
    })
    .await
}

/// 取帖子热榜。`tab_code` 为榜单代码（如 `thread_uv_num`）。
#[tauri::command]
#[specta::specta]
pub async fn get_thread_bang(
    state: State<'_, AppState>,
    tab_code: String,
) -> Result<FeedPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move { bang::get_thread_bang(client, session, &tab_code).await })
    })
    .await
}

/// 取吧热榜。`tab_code` 为榜单代码（如 `forum_like_num`）。
#[tauri::command]
#[specta::specta]
pub async fn get_forum_bang(
    state: State<'_, AppState>,
    tab_code: String,
) -> Result<Vec<BangForum>, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move { bang::get_forum_bang(client, session, &tab_code).await })
    })
    .await
}
