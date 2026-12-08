//! 贴吧相关错误类型。

use serde::Serialize;

/// 贴吧协议层错误。
#[derive(Debug, thiserror::Error)]
pub enum TiebaError {
    /// 网络请求失败（连接、超时、HTTP 状态等）。
    #[error("网络请求失败: {0}")]
    Network(reqwest::Error),

    /// 贴吧接口返回的业务错误。
    #[error("贴吧接口错误 [{code}]: {message}")]
    Api {
        /// 接口返回的错误码。
        code: i64,
        /// 接口返回的错误信息。
        message: String,
    },

    /// protobuf / JSON 解码失败，或响应内容不符合预期。
    #[error("响应数据异常: {0}")]
    Decode(String),

    /// 调用方传入的参数不合法。
    #[error("参数不合法: {0}")]
    InvalidInput(String),

    /// URL 非法。
    #[error("URL 非法: {0}")]
    InvalidUrl(String),

    /// 凭据存储读写失败（凭据管理器、凭据文件等）。
    #[error("凭据存储错误: {0}")]
    Storage(String),

    /// 内嵌网页窗口操作失败（创建窗口、导航、读写 cookie）。目前只有浏览器登录用到。
    #[error("登录窗口操作失败: {0}")]
    Window(String),

    /// 未登录或登录态失效。
    #[error("未登录或登录态失效")]
    Unauthorized,
}

// 不用 `#[from]`：reqwest::Error 的 Display 会带上完整 URL，
// 这里去掉 URL 再包装，避免查询串里的凭据（tbs 等）随错误信息进入日志和前端。
impl From<reqwest::Error> for TiebaError {
    fn from(err: reqwest::Error) -> Self {
        TiebaError::Network(err.without_url())
    }
}

impl TiebaError {
    /// 错误类别标识，用于前端分支判断。
    pub fn kind(&self) -> &'static str {
        match self {
            TiebaError::Network(_) => "network",
            TiebaError::Api { .. } => "api",
            TiebaError::Decode(_) => "decode",
            TiebaError::InvalidInput(_) => "invalid_input",
            TiebaError::InvalidUrl(_) => "invalid_url",
            TiebaError::Storage(_) => "storage",
            TiebaError::Window(_) => "window",
            TiebaError::Unauthorized => "unauthorized",
        }
    }

    /// 转换为可发给前端的可序列化载荷（不含任何敏感信息）。
    pub fn payload(&self) -> ErrorPayload {
        ErrorPayload {
            kind: self.kind(),
            code: match self {
                TiebaError::Api { code, .. } => Some(*code),
                _ => None,
            },
            message: self.to_string(),
        }
    }

    /// 按值转换，供命令层 `map_err(TiebaError::into_payload)` 使用。
    pub fn into_payload(self) -> ErrorPayload {
        self.payload()
    }
}

/// 发送给前端的可序列化错误结构（也是前端 `ErrorPayload` 类型的来源）。
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct ErrorPayload {
    /// 错误类别（network / api / decode / invalid_input / invalid_url / storage / window / unauthorized）。
    /// 前端会为没走到命令体的失败（参数反序列化失败等）补充 `framework`，见 `src/lib/ipc.ts`。
    pub kind: &'static str,
    /// 业务错误码，非接口错误时为 null。
    pub code: Option<i64>,
    /// 错误信息。
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api错误载荷() {
        let err = TiebaError::Api {
            code: 4,
            message: "吧不存在".to_owned(),
        };
        let payload = err.payload();
        assert_eq!(payload.kind, "api");
        assert_eq!(payload.code, Some(4));
        assert!(payload.message.contains("吧不存在"));
    }

    #[test]
    fn 非接口错误无业务码() {
        let err = TiebaError::InvalidUrl("ftp://x".to_owned());
        let payload = err.payload();
        assert_eq!(payload.kind, "invalid_url");
        assert_eq!(payload.code, None);
    }

    /// 构造一个带 URL 的 reqwest 错误（不联网）：非法请求头会让 client 构建失败
    fn reqwest_error() -> reqwest::Error {
        let url = url::Url::parse("https://tiebac.baidu.com/c/s/login?bdusstoken=SECRET").unwrap();
        reqwest::Client::builder()
            .user_agent("bad\nheader")
            .build()
            .expect_err("非法请求头应使 client 构建失败")
            .with_url(url)
    }

    #[test]
    fn 网络错误归为network且不含业务码() {
        let err = TiebaError::from(reqwest_error());
        assert_eq!(err.kind(), "network");
        assert_eq!(err.payload().code, None);
    }

    #[test]
    fn 网络错误信息不泄露url里的凭据() {
        let payload = TiebaError::from(reqwest_error()).payload();
        assert!(!payload.message.contains("SECRET"));
        assert!(!payload.message.contains("bdusstoken"));
    }

    #[test]
    fn 参数不合法() {
        let err = TiebaError::InvalidInput("page 必须从 1 起".to_owned());
        assert_eq!(err.kind(), "invalid_input");
    }
}
