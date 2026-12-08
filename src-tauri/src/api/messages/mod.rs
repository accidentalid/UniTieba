//! 消息中心接口：收到的赞、@ 我的、回复我的、通知；以及标记已读。
//!
//! 除「标记已读」外都需要登录态（游客态通常返回业务错误或空页）。
//! 请求字段与解析逻辑移植自：
//! - 收到的赞 [`agrees`]：Oolong（GPL-3.0）`message/MessageRemoteDataSource.kt` +
//!   `proto/AgreeMe/`（protobuf，cmd=309593）；
//! - @ 我的 [`ats`]：aiotieba（The Unlicense）`api/get_ats`
//!   （`tiebac.baidu.com` + PC 盐签名表单通道）；
//! - 回复我的 [`replys`]：aiotieba `api/get_replys`（protobuf，cmd=303007）；
//! - 推送通知 / 标记已读 [`notify`]：aiotieba `api/push_notify`（cmd=202006）、
//!   `api/set_msg_readed`（cmd=205006）。两者在参考库里都走 WebSocket 通道，
//!   本项目尚无 WS 基础设施，因此只移植编解码纯函数，不做网络调用。
//!
//! 三种列表的条目语义：
//! - 「收到的赞」的 `kind`：1 主题帖里的楼层 / 2 楼中楼回复 / 3 主题帖（Oolong 与 aiotieba 一致）；
//! - 「@ 我的」的 `kind` 是 aiotieba `ContentType` 的原值：1 主题帖 / 2 楼层 / 3 楼中楼。
//! 两者取值含义不同，前端分别按各 DTO 的注释解释。

use serde::Serialize;

/// 收到的赞（`c/u/feed/agreeme`，protobuf）。
pub mod agrees;
/// @ 我的（`c/u/feed/atme`，App 主机网页签名表单）。
pub mod ats;
/// 推送通知与标记已读（WebSocket 协议的编解码纯函数）。
pub mod notify;
/// 回复我的（`c/u/feed/replyme`，protobuf）。
pub mod replys;

pub use crate::api::discovery::user::UserBrief;

// ---- 组内共享 DTO ----

/// 消息条目里「所在主题帖」的定位信息（哪个吧的哪个帖子）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MessageThreadRef {
    /// 所在吧 id。
    pub forum_id: i64,
    /// 所在吧名。
    pub forum_name: String,
    /// 所在主题帖 id。
    pub thread_id: i64,
    /// 所在主题帖标题（服务端没给时为空）。
    pub title: String,
}

/// 消息条目里「被回复 / 被 @ 的那一层」：楼层 id + 被引用内容 + 其作者。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MessageQuotePost {
    /// 被引用楼层 id。
    pub post_id: i64,
    /// 被引用楼层的文本（已去掉「回复 @xx：」引用头）。
    pub text: String,
    /// 被引用楼层作者。「收到的赞」里恒为 null：被赞的是本人自己的楼层，
    /// 接口下发的楼层信息里没有作者资料，前端不需要展示。
    pub user: Option<UserBrief>,
}

/// 消息条目里「所在主题帖正文」：帖子 id + 首楼文本 + 帖子作者。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MessageQuoteThread {
    /// 主题帖 id。
    pub thread_id: i64,
    /// 首楼文本（已去掉「回复 @xx：」引用头）。
    pub text: String,
    /// 主题帖作者。
    pub author: Option<UserBrief>,
}

/// portrait 可能带 `?xxx` 附加段：与 aiotieba 一致，出现 `?` 时截掉末尾 13 个字符。
pub(crate) fn trim_portrait(portrait: &str) -> String {
    if portrait.contains('?') {
        let keep = portrait.chars().count().saturating_sub(13);
        portrait.chars().take(keep).collect()
    } else {
        portrait.to_owned()
    }
}

/// 链接碎片的展示文本：标题优先，标题为空时用原链接
/// （「@ 我的」与「回复我的」共用，预览里显示标题比显示长链接可读）。
pub(crate) fn link_text(title: &str, link: &str) -> String {
    if title.is_empty() {
        link.to_owned()
    } else {
        title.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_portrait截掉问号后段() {
        assert_eq!(trim_portrait("tb.1.42/r?settled=xxxx"), "tb.1.42/r");
        assert_eq!(trim_portrait("tb.1.42/r"), "tb.1.42/r");
        assert_eq!(trim_portrait("?"), "");
    }

    #[test]
    fn 链接碎片标题优先() {
        assert_eq!(link_text("帖子标题", "https://x.com"), "帖子标题");
        assert_eq!(link_text("", "https://x.com"), "https://x.com");
        assert_eq!(link_text("", ""), "");
    }
}
