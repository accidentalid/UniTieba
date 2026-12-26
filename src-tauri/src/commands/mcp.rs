//! MCP 的本机控制入口。配置直接写入剪贴板，密钥不经过 WebView。

use tauri::State;

use crate::AppState;
use crate::error::{ErrorPayload, TiebaError};
use crate::mcp::{McpConfigPart, McpConnection};

#[tauri::command]
#[specta::specta]
pub async fn mcp_connection(
    state: State<'_, AppState>,
    uid: i64,
) -> Result<Option<McpConnection>, ErrorPayload> {
    let session = state.session.read().await;
    state
        .mcp
        .connection(&session, uid)
        .await
        .map_err(TiebaError::into_payload)
}

#[tauri::command]
#[specta::specta]
pub async fn set_mcp_enabled(
    state: State<'_, AppState>,
    enabled: bool,
    uid: i64,
) -> Result<Option<McpConnection>, ErrorPayload> {
    if !enabled {
        state.mcp.stop().await;
        return Ok(None);
    }
    // 持有读锁直到启动完成，避免刚退出时旧的开启请求重新生效。
    let session = state.session.read().await;
    state
        .mcp
        .start(&state.client, &session, uid)
        .await
        .map_err(TiebaError::into_payload)?;
    state
        .mcp
        .connection(&session, uid)
        .await
        .map_err(TiebaError::into_payload)
}

#[tauri::command]
#[specta::specta]
pub async fn copy_mcp_config(
    state: State<'_, AppState>,
    uid: i64,
    part: McpConfigPart,
) -> Result<(), ErrorPayload> {
    let config = {
        let session = state.session.read().await;
        state
            .mcp
            .config(&session, uid, part)
            .await
            .map_err(TiebaError::into_payload)?
    };
    tauri::async_runtime::spawn_blocking(move || -> Result<(), arboard::Error> {
        let mut clipboard = arboard::Clipboard::new()?;
        let setter = clipboard.set();
        #[cfg(windows)]
        let setter = arboard::SetExtWindows::exclude_from_monitoring(setter);
        setter.text(config)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .ok_or_else(|| TiebaError::Storage("无法复制 MCP 配置，请稍后重试".into()).into_payload())
}
