//! Tauri 命令层：把 `api` 的接口封装成前端可调用的类型化命令。
//!
//! 每个命令同时标注 `#[tauri::command]` 与 `#[specta::specta]`，并在 [`builder`] 的
//! `collect_commands!` 里登记；命令与 DTO 的类型由 tauri-specta 导出到 `src/bindings.ts`
//! （仅调试构建、应用启动时生成）。命令统一返回 `Result<T, ErrorPayload>`，
//! 前端拿到的是 `{ status: "ok", data } | { status: "error", error }`。
//!
//! 命令按接口分组放在同名子模块里（`thread_detail` / `discovery` / `feeds`），
//! 命令体一律经 [`call`]：只做参数透传，不含业务逻辑。
//!
//! 新增命令的步骤：在对应子模块写一个带双重标注的异步函数 → 在 [`builder`] 登记 →
//! 跑一次调试版应用重新生成 `src/bindings.ts`。

mod discovery;
mod feeds;
mod thread_detail;

use std::future::Future;
use std::pin::Pin;

use tauri::State;
use tauri_specta::{Builder, ErrorHandlingMode, collect_commands};

use crate::AppState;
use crate::api::threads::get_threads as fetch_threads;
use crate::api::threads::{ThreadPage, ThreadSort};
use crate::error::{ErrorPayload, TiebaError};
use crate::http::ApiClient;
use crate::session::Session;

/// 所有命令在此登记；`lib.rs` 用它生成调用处理器与前端绑定。
pub fn builder() -> Builder<tauri::Wry> {
    let builder = Builder::<tauri::Wry>::new()
        .error_handling(ErrorHandlingMode::Result)
        // 贴吧的 tid / pid / uid / fid 都远小于 2^53，64 位整数在前端按 number 用
        .dangerously_cast_bigints_to_number()
        // 前端只会收到序列化后的值：类型按单一形态导出，而不是「序列化 | 反序列化」的联合
        .disable_serde_phases()
        .commands(collect_commands![
            get_threads,
            thread_detail::get_posts,
            thread_detail::get_comments,
            discovery::get_fid,
            discovery::get_user_info,
            discovery::get_user_threads,
            discovery::get_user_posts,
            discovery::get_forum_detail,
            discovery::get_follow_forums,
            discovery::search_threads,
            discovery::search_forums,
            discovery::search_users,
            discovery::search_suggest,
            feeds::get_personalized,
            feeds::get_hot_threads,
            feeds::get_userlike,
            feeds::get_topic_list,
            feeds::get_thread_bang,
            feeds::get_forum_bang,
        ]);
    // 调试构建额外导出类型化的 mock 助手，供浏览器联调与前端测试使用
    #[cfg(debug_assertions)]
    let builder = builder.mocks();
    builder
}

/// 命令体的公共部分：取一份会话快照（网络请求期间不占着锁），
/// 执行接口调用，并把错误转成发给前端的载荷。
pub(crate) async fn call<T>(
    state: &AppState,
    run: impl for<'a> FnOnce(
        &'a ApiClient,
        &'a Session,
    ) -> Pin<Box<dyn Future<Output = Result<T, TiebaError>> + Send + 'a>>,
) -> Result<T, ErrorPayload> {
    let session = state.session.read().await.clone();
    run(&state.client, &session)
        .await
        .map_err(TiebaError::into_payload)
}

/// 拉取指定吧的主题帖列表（游客或当前登录账号）。
#[tauri::command]
#[specta::specta]
pub async fn get_threads(
    state: State<'_, AppState>,
    fname: String,
    page: u32,
    page_size: u32,
    sort: ThreadSort,
    is_good: bool,
) -> Result<ThreadPage, ErrorPayload> {
    call(&state, |client, session| {
        Box::pin(async move {
            fetch_threads(client, session, &fname, page, page_size, sort, is_good).await
        })
    })
    .await
}
