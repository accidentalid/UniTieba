//! 登录类命令：BDUSS 登录、扫码登录、浏览器登录、当前账号、登出。
//!
//! 扫码登录的轮询状态（sign / token / Cookie / 一次性凭据）与浏览器登录的流程状态
//! 都留在 Rust 侧（`AppState::qr_login` / `AppState::browser_login`），不下发给前端。
//! 登录成功的统一收尾是 [`establish_session`]：凭据先经登录接口校验，
//! 再写入会话并持久化；校验不过的凭据不落盘。

use std::time::Duration;

use serde::Serialize;
use tauri::webview::Cookie;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::api::login::{self, LoginResult};
use crate::api::login_browser::{self as browser, BrowserAuth};
use crate::api::login_qr::{self, QrLoginView, QrStatus};
use crate::error::{ErrorPayload, TiebaError};
use crate::session::{Credentials, SelfInfo};
use crate::{AppState, MAIN_WINDOW_LABEL};

/// 登录结果：本人信息 + 凭据是否已持久化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LoginOutcome {
    /// 本人用户信息。
    pub user: SelfInfo,
    /// 凭据是否已写进凭据存储。开发期用只读 BDUSS 文件（`UNITIEBA_BDUSS_FILE`）时恒为 false：
    /// 会话已生效，但重启后读回的仍是文件里的那个账号；正式版走系统凭据服务。
    pub persisted: bool,
}

/// 当前登录的账号；若本地已保存凭据但启动校验尚未完成（或此前断网未校验成），
/// 会等待/重试校验一次后再返回，避免界面启动抢跑把已登录用户误判为游客。
#[tauri::command]
#[specta::specta]
pub async fn get_current_user(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<SelfInfo>, ErrorPayload> {
    {
        let session = state.session.read().await;
        if let Some(user) = &session.user {
            return Ok(Some(user.clone()));
        }
        if session.creds.is_none() {
            return Ok(None);
        }
    }
    Ok(crate::verify_stored_session(Some(&app), &state).await)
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

// ---------------------------------------------------------------- 扫码登录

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
    let mut poll_state = state
        .qr_login
        .lock()
        .await
        .take()
        .ok_or_else(not_started_qr)?;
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
    let poll_state = state
        .qr_login
        .lock()
        .await
        .take()
        .ok_or_else(not_started_qr)?;
    let creds = login_qr::qr_finish(&state.client, &poll_state)
        .await
        .map_err(TiebaError::into_payload)?;
    // 扫码拿到的 STOKEN 保留在凭据里
    login_with_credentials(&state, creds).await
}

/// 取消进行中的扫码登录（关闭登录框时调用）：作废轮询状态。
#[tauri::command]
#[specta::specta]
pub async fn qr_login_cancel(state: State<'_, AppState>) -> Result<(), ErrorPayload> {
    state.qr_login.lock().await.take();
    Ok(())
}

// ---------------------------------------------------------------- 浏览器登录
//
// 移植自 NeoTieba `src-tauri/src/main.rs`：open_login / complete_login /
// finalize_closed_login / finish_browser_login / cancel_browser_login，事件名与触发时机不变。
// 唯一的不同：参考库的 complete_login 把 {bduss, stoken} 发给前端，由前端校验并保存；
// 本项目规定凭据不进前端，所以这里在 Rust 侧校验并保存——browser-login-cookies 的载荷是
// 登录结果（LoginOutcome），校验不过则改发 browser-login-error（载荷是错误信息）。

/// 打开浏览器登录窗口并加载百度登录页（已经开着时只置前）。之后 Rust 侧每秒看一次
/// 登录窗口的 cookie：页面回到贴吧、且凭据与打开时不同，就自动完成登录并关窗。
/// 结果通过三个事件通知前端：`browser-login-cookies`（登录成功）、`browser-login-error`
/// （读到凭据但没通过登录校验）、`browser-login-window-closed`（登录窗口被关闭）。
#[tauri::command]
#[specta::specta]
pub async fn browser_login_open(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), ErrorPayload> {
    if let Some(window) = app.get_webview_window(browser::WINDOW_LABEL) {
        return window
            .set_focus()
            .map_err(|err| window_error("置前登录窗口", err).into_payload());
    }

    // 先开一个空白页：清 cookie 要赶在登录页加载之前
    let blank = WebviewUrl::External(
        tauri::webview::Url::parse("about:blank")
            .map_err(|err| window_error("解析空白页地址", err).into_payload())?,
    );
    let window = WebviewWindowBuilder::new(&app, browser::WINDOW_LABEL, blank)
        .title(crate::locale::text(
            browser::WINDOW_TITLE,
            "Log in to Baidu",
        ))
        .inner_size(800.0, 600.0)
        .center()
        .build()
        .map_err(|err| window_error("创建登录窗口", err).into_payload())?;

    // 尽力清掉上一次留下的百度 cookie（不保证成功），再把仍留着的凭据记为基线：
    // 之后只有与基线不同的凭据才算「刚刚登录」，旧会话不会被误判
    if let Err(err) = clear_baidu_cookies(&window).await {
        log::warn!("清理登录窗口里的百度 cookie 失败: {err}");
    }
    let baseline = match read_baidu_auth(window.clone()).await {
        Ok(auth) => auth,
        Err(err) => {
            log::warn!("读取登录窗口的 cookie 失败，按没有基线处理: {err}");
            None
        }
    };
    state.browser_login.lock().await.restart(baseline);

    // 用户直接关窗：通知前端；关之前若刚登录成，凭据还留在共用的 cookie 里，从那里兜回
    let close_app = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            finalize_closed_login(close_app.clone());
        }
    });

    let url = tauri::webview::Url::parse(browser::LOGIN_URL)
        .map_err(|err| window_error("解析登录页地址", err).into_payload())?;
    if let Err(err) = window.navigate(url) {
        let _ = window.close();
        return Err(window_error("打开登录页", err).into_payload());
    }

    // 页面回到 tieba.baidu.com（passport 登录成功后的跳转）且凭据与打开时不同 → 自动完成
    let poll_app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            {
                let state = poll_app.state::<AppState>();
                let login = state.browser_login.lock().await;
                if login.is_settled() {
                    return;
                }
            }
            let Some(login_window) = poll_app.get_webview_window(browser::WINDOW_LABEL) else {
                return;
            };
            // 读不出来（窗口正在关闭）按没有凭据处理
            let auth = read_baidu_auth(login_window.clone()).await.unwrap_or(None);
            if let Some(auth) = auth {
                let unchanged = {
                    let state = poll_app.state::<AppState>();
                    !state.browser_login.lock().await.is_fresh(&auth)
                };
                let on_tieba = login_window
                    .url()
                    .map(|url| browser::is_tieba_url(&url))
                    .unwrap_or(false);
                if !unchanged && on_tieba {
                    log::info!("登录窗口已回到贴吧，且凭据与打开时不同，自动完成登录");
                    let _ = complete_login(poll_app, Some(login_window), auth).await;
                    return;
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
    Ok(())
}

/// 用读到的凭据完成登录并通知前端（参考库 `complete_login`）。一个流程只结算一次：
/// 后台监视与关窗兜底可能同时拿到同一份凭据。校验不过时窗口不关，并发
/// `browser-login-error`；这次流程已结算，要重来得重新打开登录窗口。
async fn complete_login(
    app: AppHandle,
    login_window: Option<WebviewWindow>,
    auth: BrowserAuth,
) -> Result<(), ErrorPayload> {
    {
        let state = app.state::<AppState>();
        let mut login = state.browser_login.lock().await;
        if login.is_settled() {
            return Ok(());
        }
        login.settle();
    }
    let main = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| window_error("查找主窗口", "主窗口不存在").into_payload())?;

    let state = app.state::<AppState>();
    let outcome = match auth.into_credentials() {
        Ok(creds) => login_with_credentials(&state, creds).await,
        Err(err) => Err(err.into_payload()),
    };
    match outcome {
        Ok(outcome) => {
            main.emit("browser-login-cookies", outcome)
                .map_err(|err| window_error("发送登录成功事件", err).into_payload())?;
            // 凭据由应用自己保存：清掉网页窗口里的百度 cookie，下次登录从未登录状态开始（尽力而为）
            if let Some(login_window) = login_window {
                if let Err(err) = clear_baidu_cookies(&login_window).await {
                    log::warn!("登录后清理登录窗口里的百度 cookie 失败: {err}");
                }
                let _ = login_window.close();
            }
            Ok(())
        }
        Err(payload) => {
            log::warn!("浏览器登录：读到的凭据没通过登录校验: {}", payload.message);
            let _ = main.emit("browser-login-error", payload.message.clone());
            Err(payload)
        }
    }
}

/// 登录窗口被销毁时调用（参考库 `finalize_closed_login`）：通知前端收起「完成登录」提示；
/// 用户在刚登录成功后马上关了窗时，凭据还留在共用的 cookie 里，从主窗口读回来兜底。
fn finalize_closed_login(app: AppHandle) {
    if let Some(main) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = main.emit("browser-login-window-closed", ());
    }
    tauri::async_runtime::spawn(async move {
        let (baseline, settled) = {
            let state = app.state::<AppState>();
            let login = state.browser_login.lock().await;
            (login.baseline().cloned(), login.is_settled())
        };
        if settled {
            return;
        }
        let Some(main) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
            return;
        };
        let Ok(Some(auth)) = read_baidu_auth(main).await else {
            return;
        };
        if baseline.as_ref() != Some(&auth) {
            log::info!("登录窗口在刚登录后被关闭，从共用的 cookie 里兜回凭据");
            let _ = complete_login(app, None, auth).await;
        }
    });
}

/// 用户确认已在登录窗口完成登录后调用（参考库 `finish_browser_login`）：读取 cookie，
/// 有凭据就收。不看基线也不看页面位置——同一账号重新登录时凭据不变，自动判定不会触发。
#[tauri::command]
#[specta::specta]
pub async fn browser_login_finish(app: AppHandle) -> Result<(), ErrorPayload> {
    let window = app
        .get_webview_window(browser::WINDOW_LABEL)
        .ok_or_else(window_closed)?;
    let auth = read_baidu_auth(window.clone())
        .await
        .map_err(TiebaError::into_payload)?
        .ok_or_else(not_logged_in)?;
    complete_login(app, Some(window), auth).await
}

/// 取消进行中的浏览器登录（关闭登录框时调用）：作废本次登录并关窗。
#[tauri::command]
#[specta::specta]
pub async fn browser_login_cancel(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), ErrorPayload> {
    if let Some(window) = app.get_webview_window(browser::WINDOW_LABEL) {
        // 先标记已结算：关窗就不会再把 cookie 里的凭据兜回来
        state.browser_login.lock().await.settle();
        let _ = window.close();
    }
    Ok(())
}

/// 读一枚网页窗口里的全部 cookie（含 HttpOnly），并挑出登录凭据
/// （参考库 `read_baidu_auth`）。
async fn read_baidu_auth(window: WebviewWindow) -> Result<Option<BrowserAuth>, TiebaError> {
    Ok(browser::select_auth(&read_cookies(&window).await?))
}

/// 读网页窗口里的全部 cookie。读的是整个应用的 cookie 存储，与窗口当前停在哪个页面无关。
async fn read_cookies(window: &WebviewWindow) -> Result<Vec<Cookie<'static>>, TiebaError> {
    tauri::async_runtime::spawn_blocking({
        let window = window.clone();
        move || window.cookies()
    })
    .await
    .map_err(|err| window_error("读取网页 cookie 时", err))?
    .map_err(|err| window_error("读取网页 cookie 时", err))
}

/// 尽力清掉网页窗口里所有百度 cookie。WebView2 上按身份删除可能悄悄失败，所以删完
/// 再用「同身份、已过期」的替身覆盖一遍；调用方不能指望一定清干净（参考库 `clear_baidu_cookies`）。
/// 日志只记 cookie 的名字与域，不记值。
async fn clear_baidu_cookies(window: &WebviewWindow) -> Result<(), TiebaError> {
    let targets: Vec<Cookie<'static>> = read_cookies(window)
        .await?
        .into_iter()
        .filter(|cookie| browser::is_baidu_cookie(cookie))
        .collect();
    if targets.is_empty() {
        return Ok(());
    }

    // 一枚删失败不影响其余；是否清干净以最后重读的结果为准
    let removed = tauri::async_runtime::spawn_blocking({
        let window = window.clone();
        move || {
            let mut last_error = None;
            for cookie in targets {
                if let Err(err) = window.delete_cookie(cookie) {
                    last_error = Some(err.to_string());
                }
            }
            last_error
        }
    })
    .await;
    match removed {
        Ok(Some(err)) => log::warn!("删除登录窗口里的百度 cookie 时有失败: {err}"),
        Ok(None) => {}
        Err(err) => log::warn!("删除登录窗口里的百度 cookie 中断: {err}"),
    }

    let remaining: Vec<Cookie<'static>> = read_cookies(window)
        .await?
        .into_iter()
        .filter(|cookie| browser::is_baidu_cookie(cookie))
        .collect();
    let twins: Vec<Cookie<'static>> = remaining.iter().flat_map(browser::expired_twin).collect();
    let expired = tauri::async_runtime::spawn_blocking({
        let window = window.clone();
        move || {
            let mut last_error = None;
            for twin in twins {
                if let Err(err) = window.set_cookie(twin) {
                    last_error = Some(err.to_string());
                }
            }
            last_error
        }
    })
    .await;
    match expired {
        Ok(Some(err)) => log::warn!("覆盖登录窗口里的百度 cookie 时有失败: {err}"),
        Ok(None) => {}
        Err(err) => log::warn!("覆盖登录窗口里的百度 cookie 中断: {err}"),
    }

    let leftover: Vec<String> = read_cookies(window)
        .await?
        .iter()
        .filter(|cookie| browser::is_baidu_cookie(cookie))
        .map(|cookie| format!("{}@{}", cookie.name(), cookie.domain().unwrap_or("")))
        .collect();
    if leftover.is_empty() {
        log::info!("已清空登录窗口里的百度 cookie");
    } else {
        log::warn!(
            "登录窗口里还留着 {} 枚百度 cookie：{}",
            leftover.len(),
            leftover.join(", ")
        );
    }
    Ok(())
}

// ---------------------------------------------------------------- 公共部分

/// 退出登录：清空会话，并清除凭据存储里的凭据。
///
/// 返回是否已从凭据存储清除：false 表示会话已退出，但存储里的凭据没删掉
/// （开发期的只读 BDUSS 文件，或系统凭据管理器出错），重启后可能仍是登录态。
#[tauri::command]
#[specta::specta]
pub async fn logout(state: State<'_, AppState>) -> Result<bool, ErrorPayload> {
    state.qr_login.lock().await.take();
    {
        let mut session = state.session.write().await;
        state.mcp.stop().await;
        session.logout();
    }
    match state.store.clear() {
        Ok(()) => Ok(true),
        Err(err) => {
            log::warn!("清除已保存的凭据失败: {err}");
            Ok(false)
        }
    }
}

/// 「没有进行中的扫码登录」：尚未取码，或流程已被完成 / 取消 / 重新开始。
fn not_started_qr() -> ErrorPayload {
    TiebaError::InvalidInput("没有进行中的扫码登录，请先获取二维码".to_owned()).into_payload()
}

fn window_closed() -> ErrorPayload {
    TiebaError::InvalidInput("登录窗口未打开".to_owned()).into_payload()
}

fn not_logged_in() -> ErrorPayload {
    TiebaError::InvalidInput("未检测到登录凭据，请先在登录窗口完成登录".to_owned()).into_payload()
}

/// 窗口操作失败：`err` 来自 webview 层，不带 cookie 值。
fn window_error(what: &str, err: impl std::fmt::Display) -> TiebaError {
    TiebaError::Window(format!("{what}失败：{err}"))
}

/// 用到手的凭据完成登录：经登录接口校验（取回本人信息与 tbs），再写入会话并持久化。
async fn login_with_credentials(
    state: &AppState,
    creds: Credentials,
) -> Result<LoginOutcome, ErrorPayload> {
    let checked = login::login(&state.client, creds.bduss())
        .await
        .map_err(TiebaError::into_payload)?;
    establish_session(
        state,
        LoginResult {
            creds,
            user: checked.user,
            tbs: checked.tbs,
        },
    )
    .await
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
        state.mcp.stop().await;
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
