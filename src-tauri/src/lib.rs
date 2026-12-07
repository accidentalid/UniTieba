//! UniTieba 桌面端入口。所有贴吧 HTTP、protobuf 编解码与凭据存储都在这一侧完成，
//! webview 只负责渲染并直连图片 / 视频 CDN。

pub mod api;
#[path = "const.rs"]
pub mod consts;
pub mod error;
pub mod http;
pub mod proto;
pub mod sign;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Windows 11 用 Mica；不支持时（Windows 10）退回亚克力，再不行就保持纯色。
            // 第二个参数不是"是否启用"：Some(true) / Some(false) 是强制暗色 / 亮色，
            // None 才是跟随系统明暗。等界面真正用到半透明背景时，再改成跟随应用主题。
            #[cfg(target_os = "windows")]
            if let Some(window) = app.webview_windows().get("main")
                && window_vibrancy::apply_mica(window, None).is_err()
            {
                let _ = window_vibrancy::apply_acrylic(window, None);
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
