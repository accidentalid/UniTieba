//! UniTieba 桌面端入口。所有贴吧 HTTP、protobuf 编解码与凭据存储都在这一侧完成，
//! webview 只负责渲染并直连图片 / 视频 CDN。

pub mod api;
pub mod commands;
#[path = "const.rs"]
pub mod consts;
pub mod device;
pub mod diagnostics;
pub mod error;
pub mod http;
pub mod net;
pub mod probe_support;
pub mod proto;
pub mod session;
pub mod sign;
pub mod store;
pub mod updater;

use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{Mutex, RwLock};

use crate::api::login_browser::BrowserLogin;
use crate::api::login_qr::QrPollState;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::{SelfInfo, Session};
use crate::store::CredentialStore;

/// 主窗口的标签（定义在 `tauri.conf.json`）。
pub const MAIN_WINDOW_LABEL: &str = "main";

/// 应用全局状态，在 `setup` 里 `manage`。
pub struct AppState {
    /// 可复用的贴吧 API 客户端。
    pub client: ApiClient,
    /// 当前会话（凭据 + 登录校验结果），写操作集中在这里。
    pub session: RwLock<Session>,
    /// 本机的设备标识（`cuid_galaxy2`），点赞等照 TiebaDesktop 发送的接口要带；
    /// 每次启动生成一次，与登录态无关（见 [`device`]）。
    pub cuid: String,
    /// 凭据持久化（Windows 凭据管理器，或开发期的只读 BDUSS 文件）。
    pub store: Box<dyn CredentialStore>,
    /// 进行中的扫码登录的轮询状态（sign / token / Cookie / 一次性凭据）。
    /// 只留在 Rust 侧，不序列化、不下发前端；取码时写入，完成 / 取消时清空。
    pub qr_login: Mutex<Option<QrPollState>>,
    /// 浏览器登录的流程状态（打开登录窗口时的 cookie 基线、是否已结算）。
    /// 同样只留在 Rust 侧，不序列化、不下发前端。
    pub browser_login: Mutex<BrowserLogin>,
    /// 串行化启动 / 恢复阶段的登录态校验，避免与前端 `get_current_user` 竞态。
    pub auth_sync: Mutex<()>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = commands::builder();

    // 调试构建：把命令与 DTO 的类型导出给前端。src/bindings.ts 入库，
    // 保证不跑应用也能 typecheck；导出失败只提示，不影响应用启动。
    #[cfg(debug_assertions)]
    if let Err(err) = builder.export(
        specta_typescript::Typescript::default(),
        concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts"),
    ) {
        eprintln!("导出 TypeScript 绑定失败: {err}");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // 只保存并恢复主窗口的位置和大小；浏览器登录、安全验证等临时弹窗每次居中弹出，不写入状态文件
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_filter(|label| label == MAIN_WINDOW_LABEL)
                .build(),
        )
        .invoke_handler(builder.invoke_handler())
        .setup(|app| {
            let default_log_dir = app.path().app_log_dir()?;
            let config_dir = app.path().app_config_dir()?;
            let diag_config_path = config_dir.join("diagnostics-config.json");
            let active_log_dir =
                diagnostics::resolve_startup_log_dir(&default_log_dir, &diag_config_path);
            let _ = std::fs::create_dir_all(&active_log_dir);
            diagnostics::init(
                default_log_dir,
                active_log_dir,
                diag_config_path,
                updater::current_version_bare(),
            );
            diagnostics::install_panic_hook();

            let mut log_builder = tauri_plugin_log::Builder::new()
                .level(if cfg!(debug_assertions) {
                    log::LevelFilter::Debug
                } else {
                    log::LevelFilter::Info
                })
                .level_for("reqwest", log::LevelFilter::Warn)
                .level_for("hyper_util", log::LevelFilter::Warn)
                .level_for("hyper", log::LevelFilter::Warn)
                .level_for("tao", log::LevelFilter::Warn)
                .level_for("wry", log::LevelFilter::Warn)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .format(|out, message, record| {
                    let safe = diagnostics::redact(&message.to_string());
                    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
                    out.finish(format_args!(
                        "[{now}] [{}] [{}] {safe}",
                        record.level(),
                        record.target()
                    ))
                })
                .clear_targets()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Dispatch(
                        tauri_plugin_log::fern::Dispatch::new().chain(
                            tauri_plugin_log::fern::Output::writer(
                                Box::new(diagnostics::log_sink()) as Box<dyn std::io::Write + Send>,
                                "\n",
                            ),
                        ),
                    ),
                ));
            if cfg!(debug_assertions) {
                log_builder = log_builder.target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ));
            }
            app.handle().plugin(log_builder.build())?;

            // Windows 11 用 Mica；不支持时（Windows 10）退回亚克力，再不行就保持纯色。
            // 第二个参数不是"是否启用"：Some(true) / Some(false) 是强制暗色 / 亮色，
            // None 才是跟随系统明暗。等界面真正用到半透明背景时，再改成跟随应用主题。
            #[cfg(target_os = "windows")]
            if let Some(window) = app.webview_windows().get(MAIN_WINDOW_LABEL)
                && window_vibrancy::apply_mica(window, None).is_err()
            {
                let _ = window_vibrancy::apply_acrylic(window, None);
            }

            // 初始化会话：从凭据存储读回凭据（可能是 Windows 凭据管理器或开发期文件）。
            let store = store::default_store();
            let mut session = Session::default();
            match store.load() {
                Ok(Some(creds)) => {
                    session.creds = Some(creds);
                    log::info!("已从凭据存储读回登录凭据");
                }
                Ok(None) => {}
                Err(err) => log::warn!("读取凭据失败，保持游客态: {err}"),
            }
            let has_creds = session.creds.is_some();

            app.manage(AppState {
                client: ApiClient::new()?,
                session: RwLock::new(session),
                cuid: device::random_cuid(),
                store,
                qr_login: Mutex::new(None),
                browser_login: Mutex::new(BrowserLogin::default()),
                auth_sync: Mutex::new(()),
            });

            // 有凭据时后台调用 login 校验登录态并填充 user / tbs，校验结束通过事件通知前端；
            // 若前端在此之前查询 get_current_user，也会通过 auth_sync 等待这次校验完成。
            if has_creds {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let state = handle.state::<AppState>();
                    let _ = verify_stored_session(Some(&handle), &state).await;
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}

/// 串行校验本地已读取但尚未换取 `user` 的凭据：
/// - 若已持有 `user`，直接返回；
/// - 服务端明确拒绝（业务错误）→ 凭据已失效，清掉会话回到游客态（并清存储以免死循环）；
/// - 网络等非业务错误 → 保留凭据，后续重新拉取可再重试；
/// - 状态变化时向主窗口发出 `session-updated` 事件，消除与前端启动加载的竞态。
pub(crate) async fn verify_stored_session(
    app: Option<&AppHandle>,
    state: &AppState,
) -> Option<SelfInfo> {
    let _guard = state.auth_sync.lock().await;
    let snapshot = {
        let session = state.session.read().await;
        if let Some(user) = &session.user {
            return Some(user.clone());
        }
        session.creds.as_ref()?.bduss().to_owned()
    };

    let result = api::login::login(&state.client, &snapshot).await;
    let updated_user = {
        let mut session = state.session.write().await;
        if session.bduss() != Some(snapshot.as_str()) {
            // 校验期间用户手动登录 / 退出了，返回当前最新会话状态
            return session.user.clone();
        }
        if let Some(user) = &session.user {
            return Some(user.clone());
        }
        match result {
            Ok(login) => {
                log::info!("启动登录态校验成功：uid={}", login.user.uid);
                let user = login.user.clone();
                session.user = Some(login.user);
                session.tbs = login.tbs;
                Some(user)
            }
            Err(TiebaError::Api { code, message }) => {
                log::warn!("已保存的登录凭据失效，转为游客态: [{code}] {message}");
                session.logout();
                if let Err(err) = state.store.clear() {
                    log::warn!("清理失效凭据失败: {err}");
                }
                None
            }
            Err(err) => {
                log::warn!("登录态暂未校验（保留凭据等待重试）: {err}");
                None
            }
        }
    };

    if let Some(handle) = app
        && let Some(main) = handle.get_webview_window(MAIN_WINDOW_LABEL)
    {
        let _ = main.emit("session-updated", updated_user.clone());
    }
    updated_user
}
