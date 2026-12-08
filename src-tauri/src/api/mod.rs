//! 贴吧接口封装。
//!
//! 按链路分组目录，每组内部再按接口分文件，组的 `mod.rs` 放该组的 DTO；
//! 跨组共用的类型（内容碎片等）放在被共用的那一组里，用 `pub use` 对外暴露。
//! 每组配一个 `examples/probe_<组>.rs` 冒烟探针。
//!
//! 请求里带凭据只经 [`crate::session::Session`] 的几个助手（`common_req` /
//! `common_req_with_stoken` / `cred_form` / `tbs_form`），各接口不要自己拼 BDUSS。

use serde_json::Value;

/// 用户、吧、搜索这类发现类接口。
pub mod discovery;
/// 首页信息流：推荐、热门、关注流、榜单。
pub mod feeds;
/// 互动：点赞、收藏、关注、签到、拉黑、举报（写操作）。
pub mod interact;
pub mod login;
/// 浏览器登录（内嵌网页窗口 + 从 cookie 取凭据；窗口操作在命令层）。
pub mod login_browser;
/// 扫码登录（百度账号的网页二维码登录流程）。
pub mod login_qr;
/// 消息中心（收到的赞 / @ / 回复 / 通知）。
pub mod messages;
/// 发帖：回复、楼中楼、发新帖、图片上传（写操作）。
pub mod posting;
/// 帖子阅读链路：帖子详情、楼中楼、内容碎片解析。
pub mod thread_detail;
pub mod threads;

/// JSON 数字字段：既认数字也认数字字符串（服务端两种形态都出现过），缺失 / 非法为 0。
pub(crate) fn json_i64(value: Option<&Value>) -> i64 {
    value
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .unwrap_or(0)
}

/// JSON 字符串字段：缺失或不是字符串时为空串。
pub(crate) fn json_str(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn json辅助认数字与数字字符串() {
        let map = json!({"a": "12", "b": 34, "c": "x", "d": "", "e": " 7 "});
        assert_eq!(json_i64(map.get("a")), 12);
        assert_eq!(json_i64(map.get("b")), 34);
        assert_eq!(json_i64(map.get("c")), 0);
        assert_eq!(json_i64(map.get("d")), 0);
        assert_eq!(json_i64(map.get("e")), 7);
        assert_eq!(json_i64(map.get("zz")), 0);
        assert_eq!(json_str(map.get("a")), "12");
        assert_eq!(json_str(map.get("b")), "");
        assert_eq!(json_str(map.get("zz")), "");
    }
}
