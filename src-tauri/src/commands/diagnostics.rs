//! 诊断与日志命令：错误上报、近期日志读取、错误记录查看/清理、打开日志目录与导出诊断压缩包。

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::diagnostics::{
    self, DiagnosticRecordBrief, DiagnosticsSummary, FrontendErrorInput, LogEntry, RecordKind,
};
use crate::error::{ErrorPayload, TiebaError};

/// 读取诊断摘要（版本、构建类型、日志目录、记录计数）。
#[tauri::command]
#[specta::specta]
pub async fn get_diagnostics_summary() -> Result<DiagnosticsSummary, ErrorPayload> {
    diagnostics::summary().map_err(TiebaError::into_payload)
}

/// 列出崩溃与非预期错误记录（最新在前）。
#[tauri::command]
#[specta::specta]
pub async fn list_diagnostic_records() -> Result<Vec<DiagnosticRecordBrief>, ErrorPayload> {
    diagnostics::list_records().map_err(TiebaError::into_payload)
}

/// 读取一条崩溃或错误记录全文（已脱敏）。
#[tauri::command]
#[specta::specta]
pub async fn read_diagnostic_record(kind: RecordKind, id: String) -> Result<String, ErrorPayload> {
    diagnostics::read_record(kind, &id).map_err(TiebaError::into_payload)
}

/// 清空崩溃与错误记录。
#[tauri::command]
#[specta::specta]
pub async fn clear_diagnostic_records() -> Result<(), ErrorPayload> {
    diagnostics::clear_records().map_err(TiebaError::into_payload)
}

/// 读取最近运行日志条目（已脱敏，支持按最低级别筛选）。
#[tauri::command]
#[specta::specta]
pub async fn read_recent_logs(
    limit: u32,
    min_level: Option<String>,
) -> Result<Vec<LogEntry>, ErrorPayload> {
    diagnostics::read_recent_logs(limit as usize, min_level.as_deref())
        .map_err(TiebaError::into_payload)
}

/// 清空当前及归档运行时日志。
#[tauri::command]
#[specta::specta]
pub async fn clear_runtime_logs() -> Result<(), ErrorPayload> {
    diagnostics::clear_runtime_logs().map_err(TiebaError::into_payload)
}

/// 前端汇报未捕获异常或运行时错误。
#[tauri::command]
#[specta::specta]
pub async fn log_frontend_error(input: FrontendErrorInput) -> Result<(), ErrorPayload> {
    diagnostics::record_frontend_error(
        &input.level,
        &input.source,
        &input.kind,
        input.page.as_deref(),
        &input.message,
        input.stack.as_deref(),
    );
    Ok(())
}

/// 更新当前活跃路由标识，用于崩溃/后端报错附带页面上下文。
#[tauri::command]
#[specta::specta]
pub async fn set_diagnostic_page(page: String) -> Result<(), ErrorPayload> {
    diagnostics::set_current_page(&page);
    Ok(())
}

/// 在系统文件管理器中打开日志目录。
#[tauri::command]
#[specta::specta]
pub async fn open_log_dir(app: AppHandle) -> Result<(), ErrorPayload> {
    let dir = diagnostics::log_dir_path().map_err(TiebaError::into_payload)?;
    let _ = std::fs::create_dir_all(&dir);
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| TiebaError::Storage(format!("打开日志目录失败: {err}")).into_payload())
}

/// 打开系统文件夹选择器更改日志与诊断存储位置；取消选择时返回 null。
#[tauri::command]
#[specta::specta]
pub async fn choose_log_dir(app: AppHandle) -> Result<Option<DiagnosticsSummary>, ErrorPayload> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;

    let current = diagnostics::log_dir_path().ok();
    let (tx, rx) = tokio::sync::oneshot::channel();
    let mut builder = app.dialog().file().set_title(crate::locale::text(
        "选择日志与诊断存储文件夹",
        "Choose a folder for logs and diagnostics",
    ));
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW_LABEL) {
        builder = builder.set_parent(&window);
    }
    if let Some(ref dir) = current
        && dir.exists()
    {
        builder = builder.set_directory(dir);
    }
    builder.pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let picked = rx
        .await
        .map_err(|_| TiebaError::Window("打开目录选择窗口失败".to_owned()).into_payload())?;
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|err| TiebaError::Storage(format!("不支持的目录路径: {err}")).into_payload())?;
    diagnostics::set_custom_log_dir(Some(path))
        .map(Some)
        .map_err(TiebaError::into_payload)
}

/// 恢复日志与诊断存储位置为系统默认目录。
#[tauri::command]
#[specta::specta]
pub async fn reset_log_dir() -> Result<DiagnosticsSummary, ErrorPayload> {
    diagnostics::set_custom_log_dir(None).map_err(TiebaError::into_payload)
}

/// 打包导出脱敏后的运行日志、崩溃与错误记录到下载目录（不可用时落到日志目录），并定位到该文件。
#[tauri::command]
#[specta::specta]
pub async fn export_logs_bundle(app: AppHandle) -> Result<String, ErrorPayload> {
    use tauri::Manager;
    let export_dir = app
        .path()
        .download_dir()
        .or_else(|_| {
            diagnostics::log_dir_path()
                .map(|d| d.join("exports"))
                .map_err(|e| tauri::Error::Io(std::io::Error::other(e.to_string())))
        })
        .map_err(|err| TiebaError::Storage(format!("确定导出目录失败: {err}")).into_payload())?;
    let zip_path =
        tauri::async_runtime::spawn_blocking(move || diagnostics::export_bundle(&export_dir))
            .await
            .map_err(|err| {
                TiebaError::Storage(format!("导出诊断包任务中断: {err}")).into_payload()
            })?
            .map_err(TiebaError::into_payload)?;
    let _ = app.opener().reveal_item_in_dir(&zip_path);
    Ok(zip_path.display().to_string())
}
