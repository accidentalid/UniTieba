//! 关注 / 取消关注吧与用户（App 主机网页签名表单通道，aiotieba 移植）。
//!
//! 对照 aiotieba（The Unlicense）：
//! - `api/follow_forum/_api.py`：`/c/c/forum/like`，表单 `fid`，
//!   Referer `https://tieba.baidu.com/`；错误除 `error_code` 外还查嵌套的 `error.errno`；
//! - `api/unfollow_forum/_api.py`：`/c/c/forum/unfavolike`，同表单与 Referer，
//!   只查 `error_code`（这里多查一次嵌套错误，无副作用）；
//! - `api/follow_user/_api.py`：`/c/c/user/follow`，表单 `portrait`；
//! - `api/unfollow_user/_api.py`：`/c/c/user/unfollow`，表单 `portrait`。
//!
//! 凭据走 Cookie（通道自带，只带 BDUSS），游客调用由服务端返回未登录错误。
//! 关注 / 取关用户未实测（本项目不对真实用户做关注类实测）。

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{WriteResult, check_nested_error, send_web_signed};

const FOLLOW_FORUM_PATH: &str = "/c/c/forum/like";
const UNFOLLOW_FORUM_PATH: &str = "/c/c/forum/unfavolike";
const FOLLOW_USER_PATH: &str = "/c/c/user/follow";
const UNFOLLOW_USER_PATH: &str = "/c/c/user/unfollow";

/// aiotieba 关注吧请求带的 Referer。
const TIEBA_REFERER: &str = "https://tieba.baidu.com/";

/// 关注一个吧（需登录态）。`fid` 为吧 id。
pub async fn follow_forum(
    client: &ApiClient,
    session: &Session,
    fid: i64,
) -> Result<WriteResult, TiebaError> {
    let form = build_fid_form(fid)?;
    send_forum_op(client, session, FOLLOW_FORUM_PATH, &form).await
}

/// 取消关注一个吧（需登录态）。
///
/// 路径为 aiotieba 原样的 `/c/c/forum/unfavolike`（拼写如此，属服务端历史命名）。
pub async fn unfollow_forum(
    client: &ApiClient,
    session: &Session,
    fid: i64,
) -> Result<WriteResult, TiebaError> {
    let form = build_fid_form(fid)?;
    send_forum_op(client, session, UNFOLLOW_FORUM_PATH, &form).await
}

/// 关注一个用户（需登录态）。`portrait` 为用户的 portrait 标识
/// （如 `tb.1.xxxx`，aiotieba `follow_user` 即以此定位用户）。
pub async fn follow_user(
    client: &ApiClient,
    session: &Session,
    portrait: &str,
) -> Result<WriteResult, TiebaError> {
    let form = build_portrait_form(portrait)?;
    send_web_signed(client, session, FOLLOW_USER_PATH, &form, None).await?;
    Ok(WriteResult {})
}

/// 取消关注一个用户（需登录态）。
pub async fn unfollow_user(
    client: &ApiClient,
    session: &Session,
    portrait: &str,
) -> Result<WriteResult, TiebaError> {
    let form = build_portrait_form(portrait)?;
    send_web_signed(client, session, UNFOLLOW_USER_PATH, &form, None).await?;
    Ok(WriteResult {})
}

/// 关注 / 取关吧的统一发送点：带 aiotieba 的 Referer，并检查嵌套的 `error.errno`
/// （aiotieba 只在关注吧时查；取关吧时多查一次无副作用）。
async fn send_forum_op(
    client: &ApiClient,
    session: &Session,
    path: &str,
    form: &[(String, String)],
) -> Result<WriteResult, TiebaError> {
    let value = send_web_signed(client, session, path, form, Some(TIEBA_REFERER)).await?;
    check_nested_error(&value)?;
    Ok(WriteResult {})
}

/// 关注吧表单（纯函数）：只有 `fid`。
fn build_fid_form(fid: i64) -> Result<Vec<(String, String)>, TiebaError> {
    if fid <= 0 {
        return Err(TiebaError::InvalidInput(format!("fid 必须为正数: {fid}")));
    }
    Ok(vec![("fid".to_owned(), fid.to_string())])
}

/// 关注用户表单（纯函数）：只有 `portrait`。
fn build_portrait_form(portrait: &str) -> Result<Vec<(String, String)>, TiebaError> {
    if portrait.is_empty() {
        return Err(TiebaError::InvalidInput("portrait 不能为空".to_owned()));
    }
    Ok(vec![("portrait".to_owned(), portrait.to_owned())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 吧表单字段() {
        let form = build_fid_form(3056531).expect("form");
        assert_eq!(form, vec![("fid".to_owned(), "3056531".to_owned())]);
        assert!(matches!(
            build_fid_form(0),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_fid_form(-3),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 用户表单字段() {
        let form = build_portrait_form("tb.1.abc").expect("form");
        assert_eq!(form, vec![("portrait".to_owned(), "tb.1.abc".to_owned())]);
        assert!(matches!(
            build_portrait_form(""),
            Err(TiebaError::InvalidInput(_))
        ));
    }
}
