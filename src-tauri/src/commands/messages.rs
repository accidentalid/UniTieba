//! 消息中心的命令：收到的赞、@ 我的、回复我的。都需要登录态。

use tauri::State;

use super::call_as_user;
use crate::AppState;
use crate::api::messages::agrees::{self, AgreesPage};
use crate::api::messages::ats::{self, AtsPage};
use crate::api::messages::replys::{self, RepliesPage};
use crate::error::ErrorPayload;

/// 收到的赞一页。游标翻页：`last_agree_id` 传上一页末条的 id，首次传 0。
#[tauri::command]
#[specta::specta]
pub async fn get_agrees(
    state: State<'_, AppState>,
    last_agree_id: i64,
    rn: u32,
) -> Result<AgreesPage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(agrees::get_agrees(client, session, last_agree_id, rn))
    })
    .await
}

/// @ 我的一页（`page` 从 1 起）。
#[tauri::command]
#[specta::specta]
pub async fn get_ats(state: State<'_, AppState>, page: u32) -> Result<AtsPage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(ats::get_ats(client, session, page))
    })
    .await
}

/// 回复我的一页（`page` 从 1 起）。
#[tauri::command]
#[specta::specta]
pub async fn get_replys(
    state: State<'_, AppState>,
    page: u32,
) -> Result<RepliesPage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(replys::get_replys(client, session, page))
    })
    .await
}
