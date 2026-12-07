//! 探针共用的辅助：按环境变量构造会话。
//!
//! 只给 `src/bin/probe.rs` 与 `examples/` 下的冒烟探针用；应用本身不走这里
//! （应用用 `store::default_store`，见 `lib.rs` 的启动流程）。

use std::path::PathBuf;

use crate::api::login::login;
use crate::http::ApiClient;
use crate::session::Session;
use crate::store::{CredentialStore, FileStore};

/// 设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录，返回登录态会话；否则是游客态。
///
/// 任何路径都不打印凭据；登录失败时退回游客态并说明原因。
pub async fn session_from_env(client: &ApiClient) -> Session {
    let mut session = Session::default();
    // 与 `store::default_store` 一致：环境变量只在调试构建里生效
    let path = if cfg!(debug_assertions) {
        std::env::var("UNITIEBA_BDUSS_FILE").ok()
    } else {
        None
    };
    let Some(path) = path else {
        return session;
    };
    match FileStore(PathBuf::from(path)).load() {
        Ok(Some(creds)) => match login(client, creds.bduss()).await {
            Ok(result) => {
                session.creds = Some(result.creds);
                session.user = Some(result.user);
                session.tbs = result.tbs;
                eprintln!("（已用登录态运行）");
            }
            Err(err) => eprintln!("（登录失败，改用游客态: {err}）"),
        },
        Ok(None) => eprintln!("（UNITIEBA_BDUSS_FILE 指向的文件里没有 BDUSS，改用游客态）"),
        Err(err) => eprintln!("（读取凭据文件失败，改用游客态: {err}）"),
    }
    session
}
