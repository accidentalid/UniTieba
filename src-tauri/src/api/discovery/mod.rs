//! 发现类接口：用户信息与发帖、吧详情、查 fid、关注的吧、搜索。
//!
//! 请求字段与解析逻辑移植自 aiotieba（The Unlicense）、Oolong / NeoTieba（GPL-3.0），
//! 各文件头注明出处。

/// 查贴吧 id（fid），web 通道游客公开接口。
pub mod fid;
/// 关注的吧列表（需登录）。
pub mod follow_forums;
/// 吧详情与关注吧列表。
pub mod forum;
/// 全吧搜索：帖子 / 吧 / 用户 / 搜索联想。
pub mod search;
/// 用户信息与用户发布内容（主题帖 / 回复）。
pub mod user;
