//! 应用日志、崩溃记录与非预期错误诊断（对照 Oolong `CrashLogs` / `ErrorRecords`）。
//!
//! 职责划分：
//! - **运行时日志**：由 `lib.rs` 配 `tauri_plugin_log` 写入 `app_log_dir()/unitieba.log` 并滚动保留；
//!   格式化阶段统一过 [`redact`] 脱敏，确保 BDUSS / STOKEN / tbs / cuid 等敏感值绝不落盘。
//! - **Panic 崩溃记录**：`install_panic_hook` 捕获未恢复的 Rust panic 与调用栈写入 `crashes/`（保留 10 份）。
//! - **非预期错误记录**：后端不可预期错误（`Decode` / `Storage` / `Window` 等）与前端未捕获异常
//!   按指纹去重落盘至 `errors/`（记录 `First / Last / Count / Page / Detail`，保留 20 份）。

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, RwLock};

use chrono::Local;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::error::TiebaError;

const MAX_CRASH_FILES: usize = 10;
const MAX_ERROR_FILES: usize = 20;
const MAX_LOG_ARCHIVE_FILES: usize = 5;
const MAX_LOG_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TRACE_BYTES: usize = 48 * 1024;
const LOG_FILE_STEM: &str = "unitieba";

/// 按键长从长到短排列，避免短键抢先命中前缀（如 `bduss` 抢占 `bdusstoken`）。
const SENSITIVE_KEYS: &[&str] = &[
    "bduss_bfess",
    "cuid_galaxy2",
    "bdusstoken",
    "baiduid",
    "stoken",
    "ptoken",
    "bduss",
    "z_id",
    "cuid",
    "tbs",
];

#[derive(Debug)]
struct DiagContext {
    default_log_dir: PathBuf,
    active_log_dir: RwLock<PathBuf>,
    config_path: PathBuf,
    version: &'static str,
    build_type: &'static str,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticsConfig {
    custom_log_dir: Option<String>,
}

struct RotatingLogWriter {
    dir: PathBuf,
    file: Option<File>,
    current_size: u64,
}

impl RotatingLogWriter {
    fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            file: None,
            current_size: 0,
        }
    }

    fn current_path(&self) -> PathBuf {
        self.dir.join(format!("{LOG_FILE_STEM}.log"))
    }

    fn ensure_open(&mut self) -> std::io::Result<&mut File> {
        if self.file.is_none() {
            fs::create_dir_all(&self.dir)?;
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.current_path())?;
            self.current_size = file.metadata().map(|m| m.len()).unwrap_or(0);
            self.file = Some(file);
        }
        Ok(self.file.as_mut().expect("log file initialized"))
    }

    fn rotate(&mut self) -> std::io::Result<()> {
        if let Some(mut file) = self.file.take() {
            let _ = file.flush();
        }
        let current = self.current_path();
        if current.exists() {
            let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
            let mut archive = self.dir.join(format!("{LOG_FILE_STEM}_{stamp}.log"));
            let mut suffix = 1u32;
            while archive.exists() {
                archive = self
                    .dir
                    .join(format!("{LOG_FILE_STEM}_{stamp}-{suffix}.log"));
                suffix += 1;
            }
            fs::rename(&current, &archive)?;
        }
        prune_archive_logs(&self.dir, MAX_LOG_ARCHIVE_FILES);
        self.current_size = 0;
        let _ = self.ensure_open()?;
        Ok(())
    }

    fn write_bytes(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.current_size > 0 && self.current_size + (buf.len() as u64) > MAX_LOG_FILE_BYTES {
            let _ = self.rotate();
        }
        let file = self.ensure_open()?;
        file.write_all(buf)?;
        self.current_size += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush_file(&mut self) -> std::io::Result<()> {
        if let Some(file) = self.file.as_mut() {
            file.flush()?;
        }
        Ok(())
    }

    fn switch_dir(&mut self, new_dir: PathBuf) -> std::io::Result<()> {
        if let Some(mut old) = self.file.take() {
            let _ = old.flush();
        }
        fs::create_dir_all(&new_dir)?;
        let path = new_dir.join(format!("{LOG_FILE_STEM}.log"));
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        self.current_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        self.dir = new_dir;
        self.file = Some(file);
        Ok(())
    }

    fn truncate_current(&mut self) -> std::io::Result<()> {
        if let Some(mut old) = self.file.take() {
            let _ = old.flush();
        }
        let path = self.current_path();
        if path.exists() {
            let file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)?;
            self.current_size = 0;
            self.file = Some(file);
        } else {
            self.current_size = 0;
        }
        Ok(())
    }
}

/// 供 `tauri_plugin_log` 转发写入的动态日志文件接收器，支持运行期切换目录而不重启进程。
pub struct DynamicLogSink;

impl Write for DynamicLogSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Some(slot) = LOG_WRITER.get()
            && let Ok(mut guard) = slot.lock()
        {
            return guard.write_bytes(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if let Some(slot) = LOG_WRITER.get()
            && let Ok(mut guard) = slot.lock()
        {
            return guard.flush_file();
        }
        Ok(())
    }
}

static CONTEXT: OnceLock<DiagContext> = OnceLock::new();
static LOG_WRITER: OnceLock<Mutex<RotatingLogWriter>> = OnceLock::new();
static CURRENT_PAGE: OnceLock<Mutex<String>> = OnceLock::new();
static IO_LOCK: Mutex<()> = Mutex::new(());

fn page_slot() -> &'static Mutex<String> {
    CURRENT_PAGE.get_or_init(|| Mutex::new("-".to_owned()))
}

fn active_dir(ctx: &DiagContext) -> PathBuf {
    ctx.active_log_dir
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| ctx.default_log_dir.clone())
}

fn prune_archive_logs(dir: &Path, keep: usize) {
    let current_name = format!("{LOG_FILE_STEM}.log");
    let mut archives: Vec<(PathBuf, u128)> = collect_log_files(dir)
        .into_iter()
        .filter(|p| {
            !p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(&current_name))
        })
        .map(|p| {
            let mtime = fs::metadata(&p).map(|m| modified_millis(&m)).unwrap_or(0);
            (p, mtime)
        })
        .collect();
    archives.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    for (path, _) in archives.into_iter().skip(keep) {
        let _ = fs::remove_file(path);
    }
}

fn ensure_writable_log_dir(dir: &Path) -> Result<(), TiebaError> {
    if !dir.is_absolute() {
        return Err(TiebaError::InvalidInput(
            "日志目录必须是绝对路径".to_owned(),
        ));
    }
    fs::create_dir_all(dir)
        .map_err(|err| TiebaError::Storage(format!("创建日志目录失败: {err}")))?;
    if !dir.is_dir() {
        return Err(TiebaError::Storage("所选路径不是有效文件夹".to_owned()));
    }
    let probe_path = dir.join(format!("{LOG_FILE_STEM}.log"));
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&probe_path)
        .map_err(|err| TiebaError::Storage(format!("所选目录不可写: {err}")))?;
    Ok(())
}

/// 启动时解析日志目录：优先读取用户配置并校验可写性，无效时退回系统默认目录。
pub fn resolve_startup_log_dir(default_dir: &Path, config_path: &Path) -> PathBuf {
    if let Ok(raw) = fs::read_to_string(config_path)
        && let Ok(cfg) = serde_json::from_str::<DiagnosticsConfig>(&raw)
        && let Some(custom) = cfg.custom_log_dir
    {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if ensure_writable_log_dir(&candidate).is_ok() {
                return candidate;
            }
        }
    }
    default_dir.to_path_buf()
}

fn save_custom_dir_config(config_path: &Path, custom: Option<&Path>) -> Result<(), TiebaError> {
    if let Some(dir) = custom {
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| TiebaError::Storage(format!("保存日志目录配置失败: {err}")))?;
        }
        let payload = DiagnosticsConfig {
            custom_log_dir: Some(dir.to_string_lossy().into_owned()),
        };
        let json = serde_json::to_string_pretty(&payload)
            .map_err(|err| TiebaError::Storage(format!("序列化日志目录配置失败: {err}")))?;
        fs::write(config_path, json)
            .map_err(|err| TiebaError::Storage(format!("写入日志目录配置失败: {err}")))?;
    } else if config_path.exists() {
        let _ = fs::remove_file(config_path);
    }
    Ok(())
}

/// 初始化诊断目录与版本元数据；可在测试中跳过（未初始化时记录函数直接返回）。
pub fn init(
    default_log_dir: PathBuf,
    active_log_dir: PathBuf,
    config_path: PathBuf,
    version: &'static str,
) {
    let build_type = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let _ = LOG_WRITER.set(Mutex::new(RotatingLogWriter::new(active_log_dir.clone())));
    let _ = CONTEXT.set(DiagContext {
        default_log_dir,
        active_log_dir: RwLock::new(active_log_dir),
        config_path,
        version,
        build_type,
    });
}

/// 构造交给 `tauri_plugin_log` 的动态文件写入器。
pub fn log_sink() -> DynamicLogSink {
    DynamicLogSink
}

/// 更新前端当前活跃路由描述（用于报错与 panic 上下文）。
pub fn set_current_page(page: &str) {
    let trimmed = page.trim();
    let value = if trimmed.is_empty() {
        "-".to_owned()
    } else {
        redact(&trimmed.chars().take(160).collect::<String>())
    };
    if let Ok(mut guard) = page_slot().lock() {
        *guard = value;
    }
}

pub fn current_page() -> String {
    page_slot()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "-".to_owned())
}

/// 安装进程级 Rust Panic 捕获钩子（保留原有 hook）。
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(ctx) = CONTEXT.get() {
            let thread_name = std::thread::current()
                .name()
                .unwrap_or("unnamed")
                .to_owned();
            let location = info
                .location()
                .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
                .unwrap_or_else(|| "<unknown>".to_owned());
            let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_owned()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "non-string panic payload".to_owned()
            };
            let backtrace = std::backtrace::Backtrace::force_capture();
            let detail = format!("Thread: {thread_name} · {location} · {payload}");
            let body = format!("{detail}\n\nBacktrace:\n{backtrace}");
            let _ = write_crash_record(ctx, &detail, &body);
            log::error!("PANIC {detail}");
        }
        previous(info);
    }));
}

/// 敏感凭据脱敏：识别 URL 查询串 / 表单 / Cookie（`KEY=val`）以及 JSON（`"key":"val"`），
/// 将非空敏感值统一替换为 `***`。可幂等调用。
pub fn redact(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        // 仅在字符边界上扫描
        let Some(ch) = text[i..].chars().next() else {
            break;
        };

        // 1) JSON 形态："key": "value" / "key":"value"
        if ch == '"'
            && let Some((end_idx, replacement)) = try_redact_json_field(text, i)
        {
            out.push_str(&replacement);
            i = end_idx;
            continue;
        }

        // 2) 键值形态：KEY=value（前缀须是非标识符字符或字符串起点）
        let prev_is_ident = out
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if !prev_is_ident && let Some((end_idx, replacement)) = try_redact_kv_field(text, bytes, i)
        {
            out.push_str(&replacement);
            i = end_idx;
            continue;
        }

        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn is_sensitive_key(candidate: &str) -> bool {
    SENSITIVE_KEYS
        .iter()
        .any(|key| candidate.eq_ignore_ascii_case(key))
}

fn try_redact_kv_field(text: &str, bytes: &[u8], start: usize) -> Option<(usize, String)> {
    let rest = &text[start..];
    for &key in SENSITIVE_KEYS {
        if rest.len() > key.len()
            && rest
                .get(..key.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(key))
            && bytes.get(start + key.len()) == Some(&b'=')
        {
            let matched_key = &text[start..start + key.len()];
            let val_start = start + key.len() + 1;
            let val_end = find_kv_value_end(text, val_start);
            if val_end == val_start {
                return None;
            }
            return Some((val_end, format!("{matched_key}=***")));
        }
    }
    None
}

fn find_kv_value_end(text: &str, start: usize) -> usize {
    for (rel, ch) in text[start..].char_indices() {
        if matches!(
            ch,
            '&' | ';' | '"' | '\'' | ')' | ']' | '}' | ',' | ' ' | '\t' | '\r' | '\n'
        ) {
            return start + rel;
        }
    }
    text.len()
}

fn try_redact_json_field(text: &str, quote_start: usize) -> Option<(usize, String)> {
    let after_open = quote_start + 1;
    let key_rel_end = text[after_open..].find('"')?;
    let key_end = after_open + key_rel_end;
    let key = &text[after_open..key_end];
    if !is_sensitive_key(key) {
        return None;
    }

    let mut cursor = key_end + 1;
    while let Some(c) = text[cursor..].chars().next() {
        if c == ' ' || c == '\t' {
            cursor += c.len_utf8();
        } else {
            break;
        }
    }
    if !text[cursor..].starts_with(':') {
        return None;
    }
    cursor += 1;
    while let Some(c) = text[cursor..].chars().next() {
        if c == ' ' || c == '\t' {
            cursor += c.len_utf8();
        } else {
            break;
        }
    }
    if !text[cursor..].starts_with('"') {
        return None;
    }
    let val_start = cursor + 1;
    let mut esc = false;
    let mut val_end = None;
    for (rel, c) in text[val_start..].char_indices() {
        if esc {
            esc = false;
            continue;
        }
        if c == '\\' {
            esc = true;
            continue;
        }
        if c == '"' {
            val_end = Some(val_start + rel);
            break;
        }
    }
    let val_end = val_end?;
    if val_end == val_start {
        return None;
    }
    let prefix = &text[quote_start..val_start];
    Some((val_end + 1, format!("{prefix}***\"")))
}

/// 哪些 `TiebaError` 属于应落盘去重保留的「非预期错误」（对齐 Oolong `ErrorRecords.isUnexpectedError`）。
/// 正常的未登录提示、业务拒绝码、常规断网连接超时不进入错误清单（仍会按级别记入运行日志）。
pub fn should_record_tieba_error(err: &TiebaError) -> bool {
    match err {
        TiebaError::Decode(_)
        | TiebaError::Storage(_)
        | TiebaError::Window(_)
        | TiebaError::InvalidUrl(_) => true,
        TiebaError::Network(req_err) => !req_err.is_connect() && !req_err.is_timeout(),
        TiebaError::Api { .. } | TiebaError::InvalidInput(_) | TiebaError::Unauthorized => false,
    }
}

/// 在命令入口统一记录后端错误：非游客态错误写入运行日志；非预期错误再计入错误记录表。
pub fn record_backend_error(command: &str, err: &TiebaError) {
    if matches!(err, TiebaError::Unauthorized) {
        return;
    }
    let safe_msg = redact(&err.to_string());
    if should_record_tieba_error(err) {
        log::error!("[{command}] ({}) {safe_msg}", err.kind());
        if let Some(ctx) = CONTEXT.get() {
            let detail = format!("{command} · {safe_msg}");
            let _ = write_error_record(ctx, "backend", err.kind(), &detail, &safe_msg, None);
        }
    } else {
        log::warn!("[{command}] ({}) {safe_msg}", err.kind());
    }
}

/// 记录前端捕获的运行时异常或未预期命令错误。
pub fn record_frontend_error(
    level: &str,
    source: &str,
    kind: &str,
    page: Option<&str>,
    message: &str,
    stack: Option<&str>,
) {
    let safe_msg = redact(message);
    let safe_stack = stack.map(redact);
    let safe_page = page.map(redact);

    match level.to_ascii_lowercase().as_str() {
        "warn" => log::warn!("[webview:{source}] {safe_msg}"),
        "info" => log::info!("[webview:{source}] {safe_msg}"),
        _ => log::error!("[webview:{source}] {safe_msg}"),
    }

    if matches!(level.to_ascii_lowercase().as_str(), "error" | "fatal")
        && let Some(ctx) = CONTEXT.get()
    {
        let body = match safe_stack {
            Some(ref s) if !s.trim().is_empty() => format!("{safe_msg}\n\n{s}"),
            _ => safe_msg.clone(),
        };
        let _ = write_error_record(ctx, source, kind, &safe_msg, &body, safe_page.as_deref());
    }
}

// ---------------------------------------------------------------------------
// 文件读写与 DTO
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RecordKind {
    Crash,
    Error,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsSummary {
    pub version: String,
    pub build_type: String,
    pub os: String,
    pub arch: String,
    pub log_dir: String,
    pub default_log_dir: String,
    pub is_custom_log_dir: bool,
    pub runtime_log_bytes: u64,
    pub crash_count: u32,
    pub error_count: u32,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticRecordBrief {
    pub id: String,
    pub kind: RecordKind,
    pub category: String,
    pub title: String,
    pub first_time: String,
    pub last_time: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub time: String,
    pub level: String,
    pub target: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FrontendErrorInput {
    pub level: String,
    pub source: String,
    pub kind: String,
    pub page: Option<String>,
    pub message: String,
    pub stack: Option<String>,
}

fn crashes_dir(base: &Path) -> PathBuf {
    base.join("crashes")
}

fn errors_dir(base: &Path) -> PathBuf {
    base.join("errors")
}

fn now_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn format_local_now() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn truncate_chars(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = text[..end].to_owned();
    out.push_str("\n...[已截断]");
    out
}

fn write_crash_record(ctx: &DiagContext, detail: &str, body: &str) -> std::io::Result<()> {
    let base = active_dir(ctx);
    write_crash_record_to(
        &crashes_dir(&base),
        ctx.version,
        ctx.build_type,
        &current_page(),
        detail,
        body,
        now_millis(),
    )
}

fn write_crash_record_to(
    dir: &Path,
    version: &str,
    build_type: &str,
    page: &str,
    detail: &str,
    body: &str,
    millis: u128,
) -> std::io::Result<()> {
    let _guard = IO_LOCK.lock().ok();
    fs::create_dir_all(dir)?;
    let safe_detail = redact(detail.lines().next().unwrap_or(""))
        .chars()
        .take(200)
        .collect::<String>();
    let safe_body = redact(&truncate_chars(body, MAX_TRACE_BYTES));
    let header = [
        format!(
            "UniTieba {version} ({} {}) {build_type}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
        format!("Time: {}", format_local_now()),
        format!("Page: {page}"),
        format!("Detail: {safe_detail}"),
    ]
    .join("\n");

    let path = dir.join(format!("{millis}_panic.txt"));
    fs::write(&path, format!("{header}\n\n{safe_body}"))?;
    prune_files(dir, MAX_CRASH_FILES);
    Ok(())
}

fn write_error_record(
    ctx: &DiagContext,
    source: &str,
    kind: &str,
    detail: &str,
    body: &str,
    page_override: Option<&str>,
) -> std::io::Result<()> {
    let page = page_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(current_page);
    let base = active_dir(ctx);
    write_error_record_to(
        &errors_dir(&base),
        ctx.version,
        ctx.build_type,
        source,
        kind,
        &page,
        detail,
        body,
    )
}

#[allow(clippy::too_many_arguments)]
fn write_error_record_to(
    dir: &Path,
    version: &str,
    build_type: &str,
    source: &str,
    kind: &str,
    page: &str,
    detail: &str,
    body: &str,
) -> std::io::Result<()> {
    let _guard = IO_LOCK.lock().ok();
    fs::create_dir_all(dir)?;

    let safe_detail = redact(detail.lines().next().unwrap_or(""))
        .chars()
        .take(200)
        .collect::<String>();
    let safe_body = redact(&truncate_chars(body, MAX_TRACE_BYTES));
    let fp = fingerprint(source, kind, &safe_detail);
    let path = dir.join(format!("{fp}.txt"));
    let previous = fs::read_to_string(&path).ok();

    let now_str = format_local_now();
    let count = previous
        .as_deref()
        .and_then(|text| header_field(text, "Count"))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0)
        .saturating_add(1);
    let first = previous
        .as_deref()
        .and_then(|text| header_field(text, "First"))
        .unwrap_or_else(|| now_str.clone());

    let header = [
        format!(
            "UniTieba {version} ({} {}) {build_type}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
        format!("First: {first}"),
        format!("Last: {now_str}"),
        format!("Count: {count}"),
        format!("Source: {source}"),
        format!("Kind: {kind}"),
        format!("Page: {}", redact(page)),
        format!("Detail: {safe_detail}"),
    ]
    .join("\n");

    fs::write(&path, format!("{header}\n\n{safe_body}"))?;
    prune_files(dir, MAX_ERROR_FILES);
    Ok(())
}

/// 同一报错短指纹：把 4 位及以上动态数字（如 tid/pid/毫秒）规范成 `#`，避免刷屏。
fn fingerprint(source: &str, kind: &str, detail: &str) -> String {
    let mut normalized = String::with_capacity(detail.len());
    let mut digits = 0usize;
    for ch in detail.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
            if digits == 1 {
                normalized.push(ch);
            } else if digits == 4 {
                // 替换刚才累计的前 3 位数字为 #
                for _ in 0..3 {
                    normalized.pop();
                }
                normalized.push('#');
            } else if digits < 4 {
                normalized.push(ch);
            }
        } else {
            digits = 0;
            normalized.push(ch);
        }
    }
    let mut hasher = Md5::new();
    hasher.update(source.as_bytes());
    hasher.update(b"\n");
    hasher.update(kind.as_bytes());
    hasher.update(b"\n");
    hasher.update(normalized.as_bytes());
    let digest = hasher.finalize();
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn header_field(text: &str, field: &str) -> Option<String> {
    let head = text.split("\n\n").next().unwrap_or(text);
    let prefix = format!("{field}: ");
    head.lines()
        .find_map(|line| line.strip_prefix(&prefix).map(|v| v.trim().to_owned()))
}

fn modified_millis(meta: &fs::Metadata) -> u128 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn sorted_txt_files(dir: &Path) -> Vec<(PathBuf, u128)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, u128)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "txt") {
                let mtime = entry.metadata().map(|m| modified_millis(&m)).unwrap_or(0);
                Some((path, mtime))
            } else {
                None
            }
        })
        .collect();
    files.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    files
}

fn prune_files(dir: &Path, keep: usize) {
    let files = sorted_txt_files(dir);
    for (path, _) in files.into_iter().skip(keep) {
        let _ = fs::remove_file(path);
    }
}

fn context_or_err() -> Result<&'static DiagContext, TiebaError> {
    CONTEXT
        .get()
        .ok_or_else(|| TiebaError::Storage("诊断系统尚未初始化".to_owned()))
}

pub fn log_dir_path() -> Result<PathBuf, TiebaError> {
    Ok(active_dir(context_or_err()?))
}

/// 切换或重置自定义日志与诊断目录（立即生效并持久化至配置）。
pub fn set_custom_log_dir(custom: Option<PathBuf>) -> Result<DiagnosticsSummary, TiebaError> {
    let ctx = context_or_err()?;
    let target = custom
        .as_deref()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| ctx.default_log_dir.clone());
    ensure_writable_log_dir(&target)?;

    let _io_guard = IO_LOCK.lock().ok();
    if let Some(writer) = LOG_WRITER.get() {
        let mut guard = writer
            .lock()
            .map_err(|_| TiebaError::Storage("日志写入器状态异常".to_owned()))?;
        guard
            .switch_dir(target.clone())
            .map_err(|err| TiebaError::Storage(format!("切换日志文件失败: {err}")))?;
    }
    if let Ok(mut guard) = ctx.active_log_dir.write() {
        *guard = target.clone();
    }
    save_custom_dir_config(&ctx.config_path, custom.as_deref())?;
    drop(_io_guard);

    log::info!(
        "日志与诊断存储目录已{}",
        if custom.is_some() {
            format!("更改为 {}", target.display())
        } else {
            format!("恢复默认 {}", target.display())
        }
    );
    summary()
}

fn collect_log_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, u128, bool)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("log"))
                && name.to_ascii_lowercase().starts_with(LOG_FILE_STEM)
            {
                let is_current = name.eq_ignore_ascii_case(&format!("{LOG_FILE_STEM}.log"));
                let mtime = entry.metadata().map(|m| modified_millis(&m)).unwrap_or(0);
                Some((path, mtime, is_current))
            } else {
                None
            }
        })
        .collect();
    // 顺序：旧归档文件在前，当前 unitieba.log 在最后（保证时间从早到晚）
    files.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.cmp(&b.1)));
    files.into_iter().map(|(p, _, _)| p).collect()
}

pub fn summary() -> Result<DiagnosticsSummary, TiebaError> {
    let ctx = context_or_err()?;
    let dir = active_dir(ctx);
    let log_files = collect_log_files(&dir);
    let runtime_log_bytes = log_files
        .iter()
        .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
        .sum();
    let crash_count = sorted_txt_files(&crashes_dir(&dir)).len() as u32;
    let error_count = sorted_txt_files(&errors_dir(&dir)).len() as u32;
    Ok(DiagnosticsSummary {
        version: ctx.version.to_owned(),
        build_type: ctx.build_type.to_owned(),
        os: std::env::consts::OS.to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        is_custom_log_dir: dir != ctx.default_log_dir,
        log_dir: dir.display().to_string(),
        default_log_dir: ctx.default_log_dir.display().to_string(),
        runtime_log_bytes,
        crash_count,
        error_count,
    })
}

pub fn list_records() -> Result<Vec<DiagnosticRecordBrief>, TiebaError> {
    let ctx = context_or_err()?;
    list_records_from(&active_dir(ctx))
}

fn list_records_from(base: &Path) -> Result<Vec<DiagnosticRecordBrief>, TiebaError> {
    let mut items: Vec<(DiagnosticRecordBrief, u128)> = Vec::new();
    for (kind, dir) in [
        (RecordKind::Crash, crashes_dir(base)),
        (RecordKind::Error, errors_dir(base)),
    ] {
        for (path, mtime) in sorted_txt_files(&dir) {
            let Some(id) = path.file_name().and_then(|s| s.to_str()).map(str::to_owned) else {
                continue;
            };
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let title = header_field(&text, "Detail")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| id.clone());
            let category = match kind {
                RecordKind::Crash => "panic".to_owned(),
                RecordKind::Error => {
                    header_field(&text, "Kind").unwrap_or_else(|| "error".to_owned())
                }
            };
            let first_time = header_field(&text, "First")
                .or_else(|| header_field(&text, "Time"))
                .unwrap_or_default();
            let last_time = header_field(&text, "Last").unwrap_or_else(|| first_time.clone());
            let count = header_field(&text, "Count")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1);
            items.push((
                DiagnosticRecordBrief {
                    id,
                    kind,
                    category,
                    title,
                    first_time,
                    last_time,
                    count,
                },
                mtime,
            ));
        }
    }
    items.sort_by_key(|a| std::cmp::Reverse(a.1));
    Ok(items.into_iter().map(|(item, _)| item).collect())
}

fn validate_record_filename(id: &str) -> Result<&str, TiebaError> {
    if id.is_empty()
        || !id.ends_with(".txt")
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
    {
        return Err(TiebaError::InvalidInput("无效的日志记录标识".to_owned()));
    }
    Ok(id)
}

pub fn read_record(kind: RecordKind, id: &str) -> Result<String, TiebaError> {
    let ctx = context_or_err()?;
    let id = validate_record_filename(id)?;
    let base = active_dir(ctx);
    let dir = match kind {
        RecordKind::Crash => crashes_dir(&base),
        RecordKind::Error => errors_dir(&base),
    };
    let text = fs::read_to_string(dir.join(id))
        .map_err(|_| TiebaError::Storage("找不到对应的诊断记录".to_owned()))?;
    Ok(redact(&text))
}

pub fn clear_records() -> Result<(), TiebaError> {
    let ctx = context_or_err()?;
    let _guard = IO_LOCK.lock().ok();
    let base = active_dir(ctx);
    for dir in [crashes_dir(&base), errors_dir(&base)] {
        for (path, _) in sorted_txt_files(&dir) {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

pub fn clear_runtime_logs() -> Result<(), TiebaError> {
    let ctx = context_or_err()?;
    let _guard = IO_LOCK.lock().ok();
    if let Some(writer) = LOG_WRITER.get()
        && let Ok(mut guard) = writer.lock()
    {
        let _ = guard.truncate_current();
    }
    let base = active_dir(ctx);
    let current_name = format!("{LOG_FILE_STEM}.log");
    for path in collect_log_files(&base) {
        if path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(&current_name))
        {
            let _ = fs::OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&path);
        } else {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

pub fn read_recent_logs(
    limit: usize,
    min_level: Option<&str>,
) -> Result<Vec<LogEntry>, TiebaError> {
    let ctx = context_or_err()?;
    read_recent_logs_from(&active_dir(ctx), limit, min_level)
}

fn level_rank(level: &str) -> u8 {
    match level.to_ascii_uppercase().as_str() {
        "ERROR" => 4,
        "WARN" => 3,
        "INFO" => 2,
        "DEBUG" => 1,
        "TRACE" => 0,
        _ => 0,
    }
}

/// 解析我们约定的日志行格式：`[YYYY-MM-DD HH:MM:SS.mmm] [LEVEL] [target] message`
fn parse_log_line(line: &str) -> Option<LogEntry> {
    let rest = line.strip_prefix('[')?;
    let time_end = rest.find(']')?;
    let time = rest[..time_end].to_owned();

    let after_time = rest[time_end + 1..].trim_start();
    let rest_level = after_time.strip_prefix('[')?;
    let level_end = rest_level.find(']')?;
    let level = rest_level[..level_end].trim().to_owned();

    let after_level = rest_level[level_end + 1..].trim_start();
    let rest_target = after_level.strip_prefix('[')?;
    let target_end = rest_target.find(']')?;
    let target = rest_target[..target_end].trim().to_owned();

    let message = rest_target[target_end + 1..].trim_start().to_owned();
    Some(LogEntry {
        time,
        level,
        target,
        message,
    })
}

fn read_recent_logs_from(
    dir: &Path,
    limit: usize,
    min_level: Option<&str>,
) -> Result<Vec<LogEntry>, TiebaError> {
    let min_rank = min_level.map(level_rank).unwrap_or(0);
    let cap = limit.clamp(1, 2000);
    let mut entries: Vec<LogEntry> = Vec::new();

    for path in collect_log_files(dir) {
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        for raw_line in content.lines() {
            let line = redact(raw_line);
            if let Some(entry) = parse_log_line(&line) {
                entries.push(entry);
            } else if let Some(last) = entries.last_mut()
                && !line.is_empty()
            {
                last.message.push('\n');
                last.message.push_str(&line);
            }
        }
    }

    let mut filtered: Vec<LogEntry> = entries
        .into_iter()
        .filter(|e| level_rank(&e.level) >= min_rank)
        .collect();
    if filtered.len() > cap {
        let drain_count = filtered.len() - cap;
        filtered.drain(..drain_count);
    }
    filtered.reverse();
    Ok(filtered)
}

/// 打包当前诊断摘要、全部运行时日志、崩溃与错误记录到 zip 文件并返回路径。
pub fn export_bundle(dest_dir: &Path) -> Result<PathBuf, TiebaError> {
    let ctx = context_or_err()?;
    fs::create_dir_all(dest_dir)
        .map_err(|err| TiebaError::Storage(format!("创建导出目录失败: {err}")))?;

    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let zip_path = dest_dir.join(format!("UniTieba-diagnostics-{stamp}.zip"));
    let file = File::create(&zip_path)
        .map_err(|err| TiebaError::Storage(format!("创建诊断压缩包失败: {err}")))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let info = summary()?;
    let summary_text = format!(
        "UniTieba Diagnostics\nVersion: {} ({})\nOS: {} {}\nLogDir: {}\nRuntimeLogBytes: {}\nCrashCount: {}\nErrorCount: {}\nExportedAt: {}\n",
        info.version,
        info.build_type,
        info.os,
        info.arch,
        info.log_dir,
        info.runtime_log_bytes,
        info.crash_count,
        info.error_count,
        format_local_now()
    );
    writer
        .start_file("summary.txt", options)
        .map_err(|err| TiebaError::Storage(format!("写入压缩包失败: {err}")))?;
    writer
        .write_all(redact(&summary_text).as_bytes())
        .map_err(|err| TiebaError::Storage(format!("写入压缩包失败: {err}")))?;

    let base = active_dir(ctx);
    let mut seen_names = HashSet::new();
    for path in collect_log_files(&base) {
        if let Some(name) = path.file_name().and_then(|s| s.to_str())
            && seen_names.insert(format!("logs/{name}"))
            && let Ok(raw) = fs::read_to_string(&path)
        {
            writer
                .start_file(format!("logs/{name}"), options)
                .map_err(|err| TiebaError::Storage(format!("写入日志进压缩包失败: {err}")))?;
            writer
                .write_all(redact(&raw).as_bytes())
                .map_err(|err| TiebaError::Storage(format!("写入日志进压缩包失败: {err}")))?;
        }
    }

    for (folder, dir) in [
        ("crashes", crashes_dir(&base)),
        ("errors", errors_dir(&base)),
    ] {
        for (path, _) in sorted_txt_files(&dir) {
            if let Some(name) = path.file_name().and_then(|s| s.to_str())
                && let Ok(raw) = fs::read_to_string(&path)
            {
                writer
                    .start_file(format!("{folder}/{name}"), options)
                    .map_err(|err| TiebaError::Storage(format!("写入记录进压缩包失败: {err}")))?;
                writer
                    .write_all(redact(&raw).as_bytes())
                    .map_err(|err| TiebaError::Storage(format!("写入记录进压缩包失败: {err}")))?;
            }
        }
    }

    writer
        .finish()
        .map_err(|err| TiebaError::Storage(format!("完成诊断压缩包失败: {err}")))?;
    Ok(zip_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "unitieba-diag-test-{tag}-{}-{}",
            std::process::id(),
            now_millis()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("创建临时目录");
        dir
    }

    #[test]
    fn 敏感信息脱敏且幂等() {
        let raw =
            "Cookie: BDUSS=secret_bduss_123; STOKEN=tok_456&tbs=my_tbs_789 cuid_galaxy2=ABC_DEF";
        let once = redact(raw);
        assert!(!once.contains("secret_bduss_123"));
        assert!(!once.contains("tok_456"));
        assert!(!once.contains("my_tbs_789"));
        assert!(!once.contains("ABC_DEF"));
        assert!(once.contains("BDUSS=***"));
        assert!(once.contains("STOKEN=***"));
        assert!(once.contains("tbs=***"));
        assert!(once.contains("cuid_galaxy2=***"));
        assert_eq!(redact(&once), once);

        let json_raw = r#"{"bduss":"very_secret","stoken": "another_secret","kw":"csgo"}"#;
        let json_redacted = redact(json_raw);
        assert!(!json_redacted.contains("very_secret"));
        assert!(!json_redacted.contains("another_secret"));
        assert!(json_redacted.contains(r#""kw":"csgo""#));
    }

    #[test]
    fn 报错去重与保留上限() {
        let dir = temp_dir("errors");
        write_error_record_to(
            &dir,
            "0.1.0",
            "debug",
            "backend",
            "decode",
            "thread/123456",
            "AddPostResIdl tid=123456 失败",
            "trace-1 BDUSS=TOP_SECRET",
        )
        .expect("写第 1 次");
        write_error_record_to(
            &dir,
            "0.1.0",
            "debug",
            "backend",
            "decode",
            "thread/987654",
            "AddPostResIdl tid=987654 失败",
            "trace-2 BDUSS=TOP_SECRET_2",
        )
        .expect("写第 2 次");

        let files = sorted_txt_files(&dir);
        assert_eq!(files.len(), 1, "同指纹不同 4+ 位数字应合并去重");
        let text = fs::read_to_string(&files[0].0).expect("读取记录");
        assert_eq!(header_field(&text, "Count").as_deref(), Some("2"));
        assert!(!text.contains("TOP_SECRET"));
        assert!(!text.contains("TOP_SECRET_2"));
        assert!(text.contains("BDUSS=***"));

        // 超过保留上限自动裁剪
        for idx in 0..25 {
            write_error_record_to(
                &dir,
                "0.1.0",
                "debug",
                "frontend",
                "vue",
                "home",
                &format!("unique-err-{idx}"),
                "stack",
            )
            .expect("写入超限记录");
        }
        assert!(sorted_txt_files(&dir).len() <= MAX_ERROR_FILES);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn 日志解析与级别过滤() {
        let dir = temp_dir("logs");
        fs::write(
            dir.join("unitieba.log"),
            "[2026-12-08 21:00:00.100] [INFO] [unitieba_lib] 启动\n\
             [2026-12-08 21:00:01.200] [WARN] [unitieba_lib::commands] 失败 BDUSS=leak123\n\
             [2026-12-08 21:00:02.300] [ERROR] [webview:vue] boom\n\
             at foo.ts:10\n",
        )
        .expect("写测试日志");

        let all = read_recent_logs_from(&dir, 50, None).expect("读取全部日志");
        assert_eq!(all.len(), 3);
        // 最新在前
        assert_eq!(all[0].level, "ERROR");
        assert!(all[0].message.contains("at foo.ts:10"));
        assert!(!all[1].message.contains("leak123"));
        assert!(all[1].message.contains("BDUSS=***"));

        let warns = read_recent_logs_from(&dir, 50, Some("WARN")).expect("按级别过滤");
        assert_eq!(warns.len(), 2);
        assert!(
            warns
                .iter()
                .all(|e| e.level == "WARN" || e.level == "ERROR")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn 日志扫描兼容大小写文件名() {
        let dir = temp_dir("log-case");
        fs::write(
            dir.join("UniTieba.log"),
            "[2026-12-08 21:35:04.886] [INFO] [unitieba_lib] ok\n",
        )
        .expect("写大写日志名");
        let files = collect_log_files(&dir);
        assert_eq!(files.len(), 1);
        let logs = read_recent_logs_from(&dir, 10, None).expect("读取");
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].message, "ok");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn 校验记录标识防路径穿越() {
        assert!(validate_record_filename("../secret.txt").is_err());
        assert!(validate_record_filename("a/b.txt").is_err());
        assert!(validate_record_filename("a.exe").is_err());
        assert_eq!(
            validate_record_filename("123_panic.txt").unwrap(),
            "123_panic.txt"
        );
    }

    #[test]
    fn 自定义日志目录解析读写切换与回退() {
        let base = temp_dir("custom-cfg");
        let default_dir = base.join("default");
        let custom_dir = base.join("custom");
        let config_path = base.join("diagnostics-config.json");

        // 无配置或配置损坏时退回默认目录
        assert_eq!(
            resolve_startup_log_dir(&default_dir, &config_path),
            default_dir
        );
        fs::write(&config_path, "{broken json").expect("写损坏配置");
        assert_eq!(
            resolve_startup_log_dir(&default_dir, &config_path),
            default_dir
        );

        // 写入有效绝对路径配置后应返回自定义目录
        save_custom_dir_config(&config_path, Some(&custom_dir)).expect("保存自定义配置");
        assert_eq!(
            resolve_startup_log_dir(&default_dir, &config_path),
            custom_dir
        );
        assert!(custom_dir.join("unitieba.log").exists());

        // 动态写入器可切换到新目录并立即写入
        let another_dir = base.join("another");
        let mut writer = RotatingLogWriter::new(custom_dir.clone());
        writer.write_bytes(b"first-line\n").expect("写旧目录");
        writer.flush_file().expect("刷盘");
        writer.switch_dir(another_dir.clone()).expect("切换目录");
        writer.write_bytes(b"second-line\n").expect("写新目录");
        writer.flush_file().expect("刷盘");

        assert!(
            fs::read_to_string(custom_dir.join("unitieba.log"))
                .unwrap()
                .contains("first-line")
        );
        assert!(
            fs::read_to_string(another_dir.join("unitieba.log"))
                .unwrap()
                .contains("second-line")
        );

        // 重置配置应删除配置文件并回到默认目录
        save_custom_dir_config(&config_path, None).expect("重置配置");
        assert!(!config_path.exists());
        assert_eq!(
            resolve_startup_log_dir(&default_dir, &config_path),
            default_dir
        );

        let _ = fs::remove_dir_all(&base);
    }
}
