//! 发帖类接口的命令：回复（楼层 / 楼中楼）、发新帖、图片上传。都是写操作，
//! 全部需要登录态（经 `call_as_user`，游客得到 `unauthorized`）。
//!
//! 响应里若带了换发的 tbs（风控校验前后服务端会刷新），写回会话，下次提交自动换用
//! （对照 Oolong `PostRemoteDataSource.addPost` 对 `anti_stat.tbs` 的 `updateTbs`，
//! 提交成功与否都会写回）。
//!
//! 2026-12-08 用测试小号在冷门吧实测通过：发新帖、回帖、楼中楼、楼中楼内回复、
//! 图片上传、带图回帖（见 `api::posting` 各模块注释）。

use tauri::State;

use super::call_as_user;
use crate::AppState;
use crate::api::posting::{self, reply, thread, upload};
use crate::error::ErrorPayload;

/// 回复（新增一层楼层，或在楼中楼里回复）。首次提交 `captcha` 传 null；
/// 返回 `verificationRequired` 时，用户完成验证后带上 `captcha` 再提交一次。
#[tauri::command]
#[specta::specta]
pub async fn add_post(
    state: State<'_, AppState>,
    input: posting::ReplyInput,
    captcha: Option<posting::CaptchaAnswer>,
) -> Result<posting::PostOutcome, ErrorPayload> {
    let outcome = call_as_user(&state, |client, session| {
        Box::pin(reply::add_post(client, session, input, captcha))
    })
    .await?;
    store_fresh_tbs(&state, &outcome).await;
    Ok(outcome)
}

/// 发新帖。验证码的处理同 [`add_post`]。
#[tauri::command]
#[specta::specta]
pub async fn create_thread(
    state: State<'_, AppState>,
    input: posting::NewThreadInput,
    captcha: Option<posting::CaptchaAnswer>,
) -> Result<posting::PostOutcome, ErrorPayload> {
    let outcome = call_as_user(&state, |client, session| {
        Box::pin(thread::create_thread(client, session, input, captcha))
    })
    .await?;
    store_fresh_tbs(&state, &outcome).await;
    Ok(outcome)
}

/// 上传一张图片，返回可直接拼进正文的片段 `#(pic,picId,宽,高)`。
#[tauri::command]
#[specta::specta]
pub async fn upload_image(
    state: State<'_, AppState>,
    image: upload::ImageUpload,
) -> Result<upload::UploadedImage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(upload::upload_image(client, session, image))
    })
    .await
}

/// 服务端随发帖响应换发了 tbs 时写回会话。
async fn store_fresh_tbs(state: &AppState, outcome: &posting::PostOutcome) {
    let fresh_tbs = match outcome {
        posting::PostOutcome::Posted { fresh_tbs, .. }
        | posting::PostOutcome::VerificationRequired { fresh_tbs, .. } => fresh_tbs.as_deref(),
    };
    if let Some(tbs) = fresh_tbs.filter(|tbs| !tbs.is_empty()) {
        state.session.write().await.tbs = Some(tbs.to_owned());
    }
}
