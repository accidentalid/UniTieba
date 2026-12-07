//! 贴吧接口封装。
//!
//! 按链路分组目录，每组内部再按接口分文件，组的 `mod.rs` 放该组的 DTO；
//! 跨组共用的类型（内容碎片等）放在被共用的那一组里，用 `pub use` 对外暴露。
//! 每组配一个 `examples/probe_<组>.rs` 冒烟探针。

/// 用户、吧、搜索这类发现类接口。
pub mod discovery;
/// 首页信息流：推荐、热门、关注流、榜单。
pub mod feeds;
/// 互动：点赞、收藏、关注、签到、拉黑、举报（写操作）。
pub mod interact;
pub mod login;
/// 扫码登录（百度账号的网页二维码登录流程）。
pub mod login_qr;
/// 消息中心（收到的赞 / @ / 回复 / 通知）。
pub mod messages;
/// 发帖：回复、楼中楼、发新帖、图片上传（写操作）。
pub mod posting;
/// 帖子阅读链路：帖子详情、楼中楼、内容碎片解析。
pub mod thread_detail;
pub mod threads;
