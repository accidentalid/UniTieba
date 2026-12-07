//! 发现类接口的命令：fid、用户、吧详情、关注的吧、搜索。

use tauri::State;

use super::call;
use crate::AppState;
use crate::api::discovery::fid;
use crate::api::discovery::follow_forums::{self, FollowedForumsPage};
use crate::api::discovery::forum::{self, ForumDetail, ForumRef};
use crate::api::discovery::search::{
    self, ForumSearchResult, SearchPage, SearchSort, ThreadSearchItem, UserSearchResult,
};
use crate::api::discovery::user::{self, UserContentPage, UserProfile};
use crate::error::{ErrorPayload, TiebaError};

/// 查吧 id（fid）。公开接口，不带凭据。
#[tauri::command]
#[specta::specta]
pub async fn get_fid(state: State<'_, AppState>, fname: String) -> Result<i64, ErrorPayload> {
    call(&state, |client, _| {
        Box::pin(async move { fid::get_fid(client, &fname).await })
    })
    .await
}

/// 取用户基本信息。
#[tauri::command]
#[specta::specta]
pub async fn get_user_info(
    state: State<'_, AppState>,
    uid: i64,
) -> Result<UserProfile, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(user::get_user_info(client, session, uid))
    })
    .await
}

/// 取用户发的主题帖列表（用户主页的「帖子」页签）。
#[tauri::command]
#[specta::specta]
pub async fn get_user_threads(
    state: State<'_, AppState>,
    uid: i64,
    page: u32,
) -> Result<UserContentPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(user::get_user_threads(client, session, uid, page))
    })
    .await
}

/// 取用户的回复列表（用户主页的「回复」页签）。
#[tauri::command]
#[specta::specta]
pub async fn get_user_posts(
    state: State<'_, AppState>,
    uid: i64,
    page: u32,
    page_size: u32,
) -> Result<UserContentPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(user::get_user_posts(client, session, uid, page, page_size))
    })
    .await
}

/// 取吧详情（吧页头部）。`fid` 与 `fname` 至少给一个，`fid` 优先。
#[tauri::command]
#[specta::specta]
pub async fn get_forum_detail(
    state: State<'_, AppState>,
    fname: Option<String>,
    fid: Option<i64>,
) -> Result<ForumDetail, ErrorPayload> {
    let forum = match (fid, fname) {
        (Some(fid), _) if fid > 0 => Some(ForumRef::Fid(fid)),
        (_, Some(fname)) if !fname.is_empty() => Some(ForumRef::Name(fname)),
        _ => None,
    };
    let Some(forum) = forum else {
        return Err(
            TiebaError::InvalidInput("fid 与 fname 至少要给一个".to_owned()).into_payload(),
        );
    };
    call(&state, |client, session| {
        Box::pin(async move { forum::get_forum_detail(client, session, forum).await })
    })
    .await
}

/// 取当前登录账号关注的吧。游客态返回 `unauthorized`。
#[tauri::command]
#[specta::specta]
pub async fn get_follow_forums(
    state: State<'_, AppState>,
    page: u32,
    page_size: u32,
) -> Result<FollowedForumsPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move {
            let uid = session
                .user
                .as_ref()
                .map(|user| user.uid)
                .ok_or(TiebaError::Unauthorized)?;
            follow_forums::get_follow_forums(client, session, uid, page, page_size).await
        })
    })
    .await
}

/// 全吧搜索帖子。
#[tauri::command]
#[specta::specta]
pub async fn search_threads(
    state: State<'_, AppState>,
    word: String,
    page: u32,
    page_size: u32,
    sort: SearchSort,
) -> Result<SearchPage<ThreadSearchItem>, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move {
            search::search_threads(client, session, &word, page, page_size, sort).await
        })
    })
    .await
}

/// 搜索吧（精确匹配 + 模糊列表）。
#[tauri::command]
#[specta::specta]
pub async fn search_forums(
    state: State<'_, AppState>,
    word: String,
) -> Result<ForumSearchResult, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move { search::search_forums(client, session, &word).await })
    })
    .await
}

/// 搜索用户。
#[tauri::command]
#[specta::specta]
pub async fn search_users(
    state: State<'_, AppState>,
    word: String,
) -> Result<UserSearchResult, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move { search::search_users(client, session, &word).await })
    })
    .await
}

/// 搜索联想词。
#[tauri::command]
#[specta::specta]
pub async fn search_suggest(
    state: State<'_, AppState>,
    word: String,
) -> Result<Vec<String>, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move { search::search_suggest(client, session, &word).await })
    })
    .await
}
