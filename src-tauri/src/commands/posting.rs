//! 发帖类接口的命令：回复（楼层 / 楼中楼）、发新帖、图片上传、安全验证窗口与验证码图片。
//! 发帖 / 上传需要登录态（经 `call_as_user`，游客得到 `unauthorized`）。
//!
//! 响应里若带了换发的 tbs（风控校验前后服务端会刷新），写回会话，下次提交自动换用
//! （对照 Oolong `PostRemoteDataSource.addPost` 对 `anti_stat.tbs` 的 `updateTbs`，
//! 提交成功与否都会写回）。
//!
//! 2026-12-08 用测试小号在冷门吧实测通过：发新帖、回帖、楼中楼、楼中楼内回复、
//! 图片上传、带图回帖（见 `api::posting` 各模块注释）。

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use super::{call, call_as_user};
use crate::api::posting::{self, captcha, reply, thread, upload};
use crate::error::{ErrorPayload, TiebaError};
use crate::{AppState, MAIN_WINDOW_LABEL};

static CAPTCHA_SEQ: AtomicU64 = AtomicU64::new(1);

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

/// 由后端识别图片魔数、EXIF 旋正并完成无损直通或安全转换后分块上传。
#[tauri::command]
#[specta::specta]
pub async fn upload_raw_image(
    state: State<'_, AppState>,
    image: upload::RawImageUpload,
) -> Result<upload::UploadedImage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(upload::upload_raw_image(client, session, image))
    })
    .await
}

/// 打开网页安全验证窗口（移植自 Oolong `CaptchaPage.kt`，用于 `vcode_type == "6"`）。
///
/// 验证通过时向主窗口发 `captcha-passed`（载荷为服务端 `data` 的 JSON 串，用作重发的 `vcode`）
/// 并自动关窗；用户未完成即关窗时发 `captcha-closed`。
#[tauri::command]
#[specta::specta]
pub async fn captcha_open(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
) -> Result<(), ErrorPayload> {
    let target = captcha::captcha_url(&url).map_err(TiebaError::into_payload)?;

    // 已有旧验证窗先关掉；新窗口用递增标签，避免异步销毁期间标签冲突
    close_captcha_windows(&app);
    let label = format!(
        "{}-{}",
        captcha::WINDOW_LABEL,
        CAPTCHA_SEQ.fetch_add(1, Ordering::Relaxed)
    );

    let cookies = {
        let session = state.session.read().await;
        captcha::session_cookies(&session)
    };

    let blank = WebviewUrl::External(
        tauri::webview::Url::parse("about:blank")
            .map_err(|err| window_error("解析空白页地址", err).into_payload())?,
    );
    let settled = Arc::new(AtomicBool::new(false));
    let nav_settled = Arc::clone(&settled);
    let nav_app = app.clone();
    let nav_label = label.clone();

    let window = WebviewWindowBuilder::new(&app, &label, blank)
        .title(crate::locale::text(
            captcha::WINDOW_TITLE,
            "Security verification",
        ))
        .inner_size(460.0, 560.0)
        .center()
        .initialization_script_for_all_frames(captcha::BRIDGE_SCRIPT)
        .on_navigation(move |nav_url| {
            if let Some(vcode) = captcha::extract_callback_vcode(nav_url) {
                if !nav_settled.swap(true, Ordering::AcqRel) {
                    if let Some(main) = nav_app.get_webview_window(MAIN_WINDOW_LABEL) {
                        let _ = main.emit("captcha-passed", vcode);
                    }
                    let close_app = nav_app.clone();
                    let close_label = nav_label.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Some(win) = close_app.get_webview_window(&close_label) {
                            let _ = win.close();
                        }
                    });
                }
                return false;
            }
            captcha::is_allowed_navigation(nav_url)
        })
        .build()
        .map_err(|err| window_error("创建验证窗口", err).into_payload())?;

    // 带上当前账号的登录 cookie（与 Oolong WebSessions.attach 一致），失败不阻断打开
    if !cookies.is_empty() {
        let seed_win = window.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            for cookie in cookies {
                let _ = seed_win.set_cookie(cookie);
            }
        })
        .await;
    }

    let close_settled = Arc::clone(&settled);
    let close_app = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed)
            && !close_settled.load(Ordering::Acquire)
            && let Some(main) = close_app.get_webview_window(MAIN_WINDOW_LABEL)
        {
            let _ = main.emit("captcha-closed", ());
        }
    });

    if let Err(err) = window.navigate(target) {
        let _ = window.close();
        return Err(window_error("打开验证页", err).into_payload());
    }
    Ok(())
}

/// 关闭进行中的安全验证窗口（取消验证或弹窗关闭时调用）。
#[tauri::command]
#[specta::specta]
pub async fn captcha_close(app: AppHandle) -> Result<(), ErrorPayload> {
    close_captcha_windows(&app);
    Ok(())
}

fn close_captcha_windows(app: &AppHandle) {
    let prefix = format!("{}-", captcha::WINDOW_LABEL);
    for (label, window) in app.webview_windows() {
        if label.starts_with(&prefix) {
            let _ = window.close();
        }
    }
}

/// 取旧式字符验证码图片的字节。地址只认百度系域名（见 [`captcha::captcha_url`]）。
#[tauri::command]
#[specta::specta]
pub async fn get_captcha_image(
    state: State<'_, AppState>,
    url: String,
) -> Result<Vec<u8>, ErrorPayload> {
    call(&state, |client, _session| {
        Box::pin(async move { captcha::fetch_captcha_image(client, &url).await })
    })
    .await
}

fn window_error(action: &str, err: impl std::fmt::Display) -> TiebaError {
    TiebaError::Window(format!("{action}失败: {err}"))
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
