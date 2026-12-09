//! 应用版本与 GitHub 更新检查命令。

use crate::error::ErrorPayload;
use crate::updater::{self, AppAboutMeta, UpdateChannel, UpdateCheckResult};

/// 读取当前内置版本与开源仓库地址元数据。
#[tauri::command]
#[specta::specta]
pub async fn get_app_about_meta() -> Result<AppAboutMeta, ErrorPayload> {
    Ok(updater::about_meta())
}

/// 按所选更新通道（正式版 / 预览版）向 GitHub Releases 检查更新。
#[tauri::command]
#[specta::specta]
pub async fn check_app_update(channel: UpdateChannel) -> Result<UpdateCheckResult, ErrorPayload> {
    updater::check_update(channel)
        .await
        .map_err(|err| err.into_payload())
}
