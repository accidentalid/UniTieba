//! 登录类命令：BDUSS 登录、扫码登录三步、当前账号、登出。
//!
//! 扫码登录的轮询状态（sign / token / Cookie / 一次性凭据）留在 Rust 侧的
//! `AppState::qr_login`，不下发给前端；前端只拿到二维码图片与轮询结果。
//! 登录成功的统一收尾是 [`establish_session`]：凭据先经登录接口校验，
//! 再写入会话并持久化；校验不过的凭据不落盘。

use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::api::login::{self, LoginResult};
use crate::api::login_qr::{self, QrLoginView, QrStatus};
use crate::error::{ErrorPayload, TiebaError};
use crate::session::SelfInfo;

/// 登录结果：本人信息 + 凭据是否已持久化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LoginOutcome {
    /// 本人用户信息。
    pub user: SelfInfo,
    /// 凭据是否已写进凭据存储。开发期用只读 BDUSS 文件（`UNITIEBA_BDUSS_FILE`）时恒为 false：
    /// 会话已生效，但重启后读回的仍是文件里的那个账号；正式版走 Windows 凭据管理器。
    pub persisted: bool,
}

/// 当前登录的账号；游客为 null。
#[tauri::command]
#[specta::specta]
pub async fn get_current_user(
    state: State<'_, AppState>,
) -> Result<Option<SelfInfo>, ErrorPayload> {
    let user = state.session.read().await.user.clone();
    Ok(user)
}

/// 用 BDUSS 登录：校验凭据并取回本人信息与 tbs。错误信息不回显 BDUSS。
#[tauri::command]
#[specta::specta]
pub async fn login_with_bduss(
    state: State<'_, AppState>,
    bduss: String,
) -> Result<LoginOutcome, ErrorPayload> {
    let login = login::login(&state.client, &bduss)
        .await
        .map_err(TiebaError::into_payload)?;
    establish_session(&state, login).await
}

/// 开始扫码登录：返回二维码图片与建议的轮询间隔。轮询状态留在 Rust 侧；
/// 重新调用会作废上一次的二维码。
#[tauri::command]
#[specta::specta]
pub async fn qr_login_start(state: State<'_, AppState>) -> Result<QrLoginView, ErrorPayload> {
    let (view, poll_state) = login_qr::qr_start(&state.client)
        .await
        .map_err(TiebaError::into_payload)?;
    *state.qr_login.lock().await = Some(poll_state);
    Ok(view)
}

/// 轮询一次扫码状态。无人扫码时这次调用会挂到服务端的长轮询窗口结束（约 30 秒）才返回，
/// 前端拿到结果后等 `pollIntervalMs` 再发起下一次；同一时间只发一个轮询。
#[tauri::command]
#[specta::specta]
pub async fn qr_login_poll(state: State<'_, AppState>) -> Result<QrStatus, ErrorPayload> {
    // 轮询期间（最长约 45 秒）不占着锁：把状态取出来用，结束后只在槽位仍空时放回；
    // 期间若已重新取码或取消，旧状态作废
    let mut poll_state = state.qr_login.lock().await.take().ok_or_else(not_started)?;
    let result = login_qr::qr_poll(&state.client, &mut poll_state).await;
    let mut slot = state.qr_login.lock().await;
    if slot.is_none() {
        *slot = Some(poll_state);
    }
    result.map_err(TiebaError::into_payload)
}

/// 用户在手机上确认后，用一次性凭据换取正式凭据并登录。
/// 一次性凭据用后即弃：这条命令只能成功调用一次，之后再调会报「没有进行中的扫码登录」。
#[tauri::command]
#[specta::specta]
pub async fn qr_login_finish(state: State<'_, AppState>) -> Result<LoginOutcome, ErrorPayload> {
    let poll_state = state.qr_login.lock().await.take().ok_or_else(not_started)?;
    let creds = login_qr::qr_finish(&state.client, &poll_state)
        .await
        .map_err(TiebaError::into_payload)?;
    drop(poll_state);
    // 凭据已到手：经登录接口校验，取回本人信息与 tbs。
    // 扫码拿到的 STOKEN 保留在凭据里（登录接口自己构造的凭据不带 STOKEN）。
    let checked = login::login(&state.client, creds.bduss()).await;
    let login = match checked {
        Ok(checked) => LoginResult {
            creds,
            user: checked.user,
            tbs: checked.tbs,
        },
        Err(err) => {
            log::warn!("扫码拿到的凭据未通过登录校验: {err}");
            return Err(err.into_payload());
        }
    };
    establish_session(&state, login).await
}

/// 取消进行中的扫码登录（关闭登录框时调用）：作废轮询状态。
#[tauri::command]
#[specta::specta]
pub async fn qr_login_cancel(state: State<'_, AppState>) -> Result<(), ErrorPayload> {
    state.qr_login.lock().await.take();
    Ok(())
}

/// 退出登录：清空会话，并清除凭据存储里的凭据。
///
/// 返回是否已从凭据存储清除：false 表示会话已退出，但存储里的凭据没删掉
/// （开发期的只读 BDUSS 文件，或系统凭据管理器出错），重启后可能仍是登录态。
#[tauri::command]
#[specta::specta]
pub async fn logout(state: State<'_, AppState>) -> Result<bool, ErrorPayload> {
    state.qr_login.lock().await.take();
    state.session.write().await.logout();
    match state.store.clear() {
        Ok(()) => Ok(true),
        Err(err) => {
            log::warn!("清除已保存的凭据失败: {err}");
            Ok(false)
        }
    }
}

/// 「没有进行中的扫码登录」：尚未取码，或流程已被完成 / 取消 / 重新开始。
fn not_started() -> ErrorPayload {
    TiebaError::InvalidInput("没有进行中的扫码登录，请先获取二维码".to_owned()).into_payload()
}

/// 登录成功的统一收尾（凭据已校验）：持久化凭据，再写入会话。
/// 持久化失败不算登录失败——会话照常生效，由 `persisted` 告知前端。
async fn establish_session(
    state: &AppState,
    login: LoginResult,
) -> Result<LoginOutcome, ErrorPayload> {
    let persisted = match state.store.save(&login.creds) {
        Ok(()) => true,
        Err(err) => {
            log::warn!("凭据未能持久化: {err}");
            false
        }
    };
    let user = login.user.clone();
    {
        let mut session = state.session.write().await;
        session.creds = Some(login.creds);
        session.user = Some(login.user);
        session.tbs = login.tbs;
    }
    log::info!(
        "已登录：uid={}，凭据{}",
        user.uid,
        if persisted { "已保存" } else { "未保存" }
    );
    Ok(LoginOutcome { user, persisted })
}
