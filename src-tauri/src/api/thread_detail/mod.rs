//! 帖子阅读链路：帖子详情（楼层列表）、楼中楼、内容碎片解析。
//!
//! 请求字段与解析逻辑移植自 aiotieba（The Unlicense），文件头注明出处。

/// 楼中楼接口 `get_comments`（cmd 302002）。
pub mod comments;
/// 内容碎片归一化（`PbContent` → `ContentFragment`）与看帖页共用 DTO。
pub mod content;
/// 帖子详情接口 `get_posts`（cmd 302001）。
pub mod posts;
