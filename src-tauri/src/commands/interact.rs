//! 互动类接口的命令：点赞 / 踩、收藏、关注、签到、拉黑、举报。
//!
//! 除收藏列表、签到状态、拉黑状态查询外都是写操作，全部需要登录态（经 `call_as_user`，
//! 游客得到 `unauthorized`）。

use tauri::State;

use super::{call, call_as_user};
use crate::AppState;
use crate::api::interact::agree as agree_api;
use crate::api::interact::blacklist;
use crate::api::interact::follow;
use crate::api::interact::report;
use crate::api::interact::sign;
use crate::api::interact::store;
use crate::api::interact::{
    AgreeAction, AgreeResult, AgreeTarget, BlacklistPermissions, MSignQuota, MSignResult,
    ReportInfo, SignForumResult, SignStatusPage, StoredThreadsPage, WriteResult,
};
use crate::error::{ErrorPayload, TiebaError};

/// 点赞 / 踩 / 撤销。`target` 指明主题帖（用首楼 pid）、楼层或楼中楼。
#[tauri::command]
#[specta::specta]
pub async fn agree(
    state: State<'_, AppState>,
    target: AgreeTarget,
    action: AgreeAction,
) -> Result<AgreeResult, ErrorPayload> {
    // 设备标识属于应用状态而不是会话，先取出来再进调用
    let cuid = state.cuid.clone();
    call_as_user(&state, |client, session| {
        Box::pin(async move { agree_api::agree(client, session, &cuid, target, action).await })
    })
    .await
}

/// 收藏帖子（主题帖传首楼 pid）。
#[tauri::command]
#[specta::specta]
pub async fn store_thread(
    state: State<'_, AppState>,
    thread_id: i64,
    post_id: i64,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(store::store_thread(client, session, thread_id, post_id))
    })
    .await
}

/// 取消收藏帖子。`forum_id` 为帖子所属吧 id，不知道时传 null。
#[tauri::command]
#[specta::specta]
pub async fn unstore_thread(
    state: State<'_, AppState>,
    thread_id: i64,
    forum_id: Option<i64>,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(store::unstore_thread(client, session, thread_id, forum_id))
    })
    .await
}

/// 收藏列表一页。`offset` 从 0 起。
#[tauri::command]
#[specta::specta]
pub async fn get_stored_threads(
    state: State<'_, AppState>,
    offset: u32,
    page_size: u32,
) -> Result<StoredThreadsPage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(store::get_stored_threads(
            client, session, offset, page_size,
        ))
    })
    .await
}

/// 关注吧。
#[tauri::command]
#[specta::specta]
pub async fn follow_forum(
    state: State<'_, AppState>,
    fid: i64,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(follow::follow_forum(client, session, fid))
    })
    .await
}

/// 取消关注吧。
#[tauri::command]
#[specta::specta]
pub async fn unfollow_forum(
    state: State<'_, AppState>,
    fid: i64,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(follow::unfollow_forum(client, session, fid))
    })
    .await
}

/// 关注用户（按 portrait 标识）。
#[tauri::command]
#[specta::specta]
pub async fn follow_user(
    state: State<'_, AppState>,
    portrait: String,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(async move { follow::follow_user(client, session, &portrait).await })
    })
    .await
}

/// 取消关注用户（按 portrait 标识）。
#[tauri::command]
#[specta::specta]
pub async fn unfollow_user(
    state: State<'_, AppState>,
    portrait: String,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(async move { follow::unfollow_user(client, session, &portrait).await })
    })
    .await
}

/// 单个吧签到。
#[tauri::command]
#[specta::specta]
pub async fn sign_forum(
    state: State<'_, AppState>,
    fid: i64,
    fname: String,
) -> Result<SignForumResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(async move { sign::sign_forum(client, session, fid, &fname).await })
    })
    .await
}

/// 一键签到。
///
/// 注意：`forum_ids` **不限制范围**——服务端会给该账号全部关注的吧签到
/// （见 `api::interact::sign::sign_forums` 的注释）。前端必须在用户明确确认后才能调用。
#[tauri::command]
#[specta::specta]
pub async fn sign_forums(
    state: State<'_, AppState>,
    forum_ids: Vec<i64>,
) -> Result<MSignResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(async move { sign::sign_forums(client, session, &forum_ids).await })
    })
    .await
}

/// 一键签到的配额（覆盖的最低等级与最多吧数）。
#[tauri::command]
#[specta::specta]
pub async fn get_msign_quota(state: State<'_, AppState>) -> Result<MSignQuota, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(sign::get_msign_quota(client, session))
    })
    .await
}

/// 关注的吧今天的签到状态一页（`page` 从 1 起）。
#[tauri::command]
#[specta::specta]
pub async fn get_today_sign_list(
    state: State<'_, AppState>,
    page: u32,
    page_size: u32,
) -> Result<SignStatusPage, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(sign::get_today_sign_list(client, session, page, page_size))
    })
    .await
}

/// 拉黑 / 取消拉黑用户：三项权限全为 false 即取消拉黑。
#[tauri::command]
#[specta::specta]
pub async fn set_blacklist(
    state: State<'_, AppState>,
    uid: i64,
    permissions: BlacklistPermissions,
) -> Result<WriteResult, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(blacklist::set_blacklist(client, session, uid, permissions))
    })
    .await
}

/// 查询对某位用户的拉黑设置。
#[tauri::command]
#[specta::specta]
pub async fn get_black_info(
    state: State<'_, AppState>,
    uid: i64,
) -> Result<BlacklistPermissions, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(blacklist::get_black_info(client, session, uid))
    })
    .await
}

/// 举报入口：服务端为举报某一层（`pid`）准备的网页地址。
#[tauri::command]
#[specta::specta]
pub async fn get_report_url(
    state: State<'_, AppState>,
    pid: i64,
) -> Result<ReportInfo, ErrorPayload> {
    call_as_user(&state, |client, session| {
        Box::pin(report::get_report_url(client, session, pid))
    })
    .await
}

/// 将网络下载的图片字节解码为 RGBA8 像素数据，供写入系统剪贴板。
fn decode_rgba_image(bytes: &[u8]) -> Result<(usize, usize, Vec<u8>), TiebaError> {
    let decoded = image::load_from_memory(bytes)
        .map_err(|err| TiebaError::Decode(format!("图片解码失败: {err}")))?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    Ok((width as usize, height as usize, rgba.into_raw()))
}

/// 下载网络图片并写入系统剪贴板（先过 `net::validate_url` 安全校验，支持 PNG/JPEG/GIF/WebP）。
#[tauri::command]
#[specta::specta]
pub async fn copy_image(state: State<'_, AppState>, url: String) -> Result<(), ErrorPayload> {
    call(&state, |client, _| {
        Box::pin(async move {
            let bytes = client.get_bytes(&url).await?;
            tokio::task::spawn_blocking(move || {
                let (width, height, raw) = decode_rgba_image(&bytes)?;
                let mut clipboard = arboard::Clipboard::new()
                    .map_err(|err| TiebaError::Storage(format!("访问系统剪贴板失败: {err}")))?;
                clipboard
                    .set_image(arboard::ImageData {
                        width,
                        height,
                        bytes: std::borrow::Cow::Owned(raw),
                    })
                    .map_err(|err| TiebaError::Storage(format!("写入剪贴板失败: {err}")))?;
                Ok(())
            })
            .await
            .map_err(|err| TiebaError::Storage(format!("图片复制任务中断: {err}")))?
        })
    })
    .await
}

// 只按文件内容选择扩展名，保存原始字节以保留 GIF 动画及图片质量。
fn image_extension(bytes: &[u8]) -> Result<&'static str, TiebaError> {
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg) => Ok("jpg"),
        Ok(image::ImageFormat::Png) => Ok("png"),
        Ok(image::ImageFormat::Gif) => Ok("gif"),
        Ok(image::ImageFormat::WebP) => Ok("webp"),
        _ => Err(TiebaError::Decode("无法识别图片格式".into())),
    }
}

/// 将原图另存到用户在系统对话框选择的文件。取消返回 false。
#[tauri::command]
#[specta::specta]
pub async fn save_image(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    url: String,
) -> Result<bool, ErrorPayload> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;

    call(&state, |client, _| {
        Box::pin(async move {
            let bytes = client.get_bytes(&url).await?;
            let ext = image_extension(&bytes)?;
            let mut dialog = app
                .dialog()
                .file()
                .set_title(crate::locale::text("保存图片", "Save image"))
                .add_filter(crate::locale::text("图片", "Images"), &[ext])
                .set_file_name(format!(
                    "UniTieba-{}.{ext}",
                    chrono::Local::now().format("%Y%m%d-%H%M%S")
                ));
            if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW_LABEL) {
                dialog = dialog.set_parent(&window);
            }
            let (tx, rx) = tokio::sync::oneshot::channel();
            dialog.save_file(move |file| {
                let _ = tx.send(file);
            });
            let Some(file) = rx
                .await
                .map_err(|_| TiebaError::Storage("打开保存窗口失败".into()))?
            else {
                return Ok(false);
            };
            let path = file
                .into_path()
                .map_err(|_| TiebaError::Storage("不支持的文件位置".into()))?;
            if !path
                .extension()
                .is_some_and(|name| name.eq_ignore_ascii_case(ext))
            {
                return Err(TiebaError::InvalidInput(format!("请选择 .{ext} 文件名")));
            }
            tokio::task::spawn_blocking(move || {
                std::fs::write(path, bytes).map_err(|_| {
                    TiebaError::Storage("图片保存失败，请检查目录权限和剩余空间".into())
                })?;
                Ok(true)
            })
            .await
            .map_err(|_| TiebaError::Storage("图片保存任务中断".into()))?
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 解码剪贴板图片容错与尺寸正确() {
        let mut buf = std::io::Cursor::new(Vec::new());
        let img = image::RgbaImage::from_pixel(2, 3, image::Rgba([10, 20, 30, 255]));
        img.write_to(&mut buf, image::ImageFormat::Png)
            .expect("编码测试 PNG");
        assert_eq!(image_extension(buf.get_ref()).unwrap(), "png");
        assert_eq!(image_extension(b"GIF89a").unwrap(), "gif");
        assert!(image_extension(b"<html>").is_err());
        let (w, h, raw) = decode_rgba_image(buf.get_ref()).expect("解码测试 PNG");
        assert_eq!((w, h), (2, 3));
        assert_eq!(raw.len(), 2 * 3 * 4);
        assert!(matches!(
            decode_rgba_image(b"not an image"),
            Err(TiebaError::Decode(_))
        ));
    }
}
