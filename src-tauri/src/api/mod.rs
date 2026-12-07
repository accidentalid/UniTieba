//! 贴吧接口封装（一个文件一个接口）。
//!
//! 分成三组目录，每组内部再按接口分文件；跨组共用的类型不放这里，另议。

/// 用户、吧、搜索这类发现类接口。
pub mod discovery;
/// 首页信息流：推荐、热门。
pub mod feeds;
pub mod login;
/// 帖子阅读链路：帖子详情、楼中楼、内容碎片解析。
pub mod thread_detail;
pub mod threads;
