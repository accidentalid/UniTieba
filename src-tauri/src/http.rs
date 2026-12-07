//! 贴吧 HTTP 客户端：protobuf 通道与 App 表单通道。
//!
//! 请求构造拆成纯函数便于单测；日志只记录路径、cmd、字节数，
//! 绝不输出 BDUSS / STOKEN / tbs 等凭据。
//! 两种请求的格式移植自 aiotieba `core/http.py`（The Unlicense）。

use std::time::Duration;

use bytes::Bytes;
use reqwest::Response;
use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::redirect::Policy;
use serde_json::Value;
use url::form_urlencoded::Serializer;

use crate::consts::{APP_BASE_HOST, CLIENT_TYPE_ANDROID, LATEST_VERSION, USER_AGENT};
use crate::error::TiebaError;
use crate::sign::sign_app;

/// protobuf 通道使用的 multipart 边界（服务端不校验边界内容，固定值即可，与 aiotieba 一致）。
const PROTO_BOUNDARY: &str = "-*endfield-";
/// 与 [`PROTO_BOUNDARY`] 对应的 Content-Type（`HeaderValue::from_static` 需要静态串，无法拼接）。
const PROTO_CONTENT_TYPE: &str = "multipart/form-data; boundary=-*endfield-";

/// 单个响应体的字节上限。帖子列表 / 详情页远小于此值，超限说明服务端行为异常。
const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;

/// 最多跟随几跳重定向。
const MAX_REDIRECTS: usize = 3;

/// 贴吧 API 客户端，持有可复用的底层 HTTP 连接池。
pub struct ApiClient {
    client: reqwest::Client,
}

impl ApiClient {
    /// 创建客户端：统一 UA、总超时 15s、连接超时 8s、gzip 解压、仅跟随同主机重定向。
    pub fn new() -> Result<Self, TiebaError> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(15))
            .tcp_keepalive(Duration::from_secs(30))
            .redirect(redirect_policy())
            .build()
            .map_err(TiebaError::Network)?;
        Ok(Self { client })
    }

    /// protobuf 通道：`POST {host}{path}?cmd={cmd}`，multipart 单文件部件，
    /// 请求头 `x_bd_data_type: protobuf`，响应体即 protobuf 字节，无需 sign。
    pub async fn proto(
        &self,
        cmd: u32,
        path: &str,
        req_bytes: Vec<u8>,
    ) -> Result<Bytes, TiebaError> {
        let url = format!("https://{APP_BASE_HOST}{path}?cmd={cmd}");
        let body = build_proto_body(PROTO_BOUNDARY, &req_bytes);

        log::debug!(
            "proto 请求 path={path} cmd={cmd} 请求体 {} 字节",
            body.len()
        );

        let response = self
            .client
            .post(&url)
            .headers(proto_headers())
            .body(body)
            .send()
            .await?;

        let bytes = read_body(response).await?;
        log::debug!(
            "proto 响应 path={path} cmd={cmd} 响应体 {} 字节",
            bytes.len()
        );
        Ok(bytes)
    }

    /// App 表单通道：补公共参数、App 盐签名后以 urlencoded 表单发送，解析 JSON 响应。
    pub async fn app_form(
        &self,
        path: &str,
        form: &[(String, String)],
    ) -> Result<Value, TiebaError> {
        let body = sign_and_encode(form);
        let url = format!("https://{APP_BASE_HOST}{path}");

        log::debug!("form 请求 path={path} 表单 {} 字节", body.len());

        let response = self
            .client
            .post(&url)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await?;

        let bytes = read_body(response).await?;

        // 风控等情况会返回 HTML 页面：先取字节再解析，解析失败归为响应异常而不是网络错误
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|err| TiebaError::Decode(format!("JSON: {err}")))?;
        check_app_error(&value)?;
        Ok(value)
    }
}

/// 只跟随"同一 scheme + 同一主机"的重定向，最多 [`MAX_REDIRECTS`] 跳。
/// 其余重定向不跟随，响应原样交给调用方，由 [`check_status`] 判为异常——
/// 带凭据的请求不应被引导到别的主机。
fn redirect_policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            return attempt.error("重定向次数过多");
        }
        let target = attempt.url();
        let same_host = attempt.previous().first().is_some_and(|from| {
            from.scheme() == target.scheme() && from.host_str() == target.host_str()
        });
        if same_host {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// 读取响应体并限制大小。接口的主机是固定的，这里只是防止异常响应占满内存。
async fn read_body(response: Response) -> Result<Bytes, TiebaError> {
    // 未跟随的重定向会原样返回，而 error_for_status 不处理 3xx，要先拦下
    let status = response.status();
    if status.is_redirection() {
        return Err(TiebaError::Decode(format!("未跟随的重定向 ({status})")));
    }
    // 4xx / 5xx 转成网络错误（From 转换时会去掉 URL）
    let response = response.error_for_status()?;
    let too_large = || TiebaError::Decode(format!("响应体超过 {MAX_BODY_BYTES} 字节"));
    if response
        .content_length()
        .is_some_and(|len| len > MAX_BODY_BYTES as u64)
    {
        return Err(too_large());
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_BODY_BYTES {
        return Err(too_large());
    }
    Ok(bytes)
}

/// 检查 App 表单通道 JSON 响应里的业务错误码。
///
/// `error_code` 既可能是数字也可能是数字字符串（aiotieba 一律用 `int(...)` 转换），
/// 两种形态都要认，非 0 即为业务错误。字段缺失时交由各接口自己校验响应结构。
pub fn check_app_error(value: &Value) -> Result<(), TiebaError> {
    let Some(raw) = value.get("error_code") else {
        return Ok(());
    };
    if raw.is_null() {
        return Ok(());
    }
    let code = raw
        .as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("error_code 无法识别: {raw}")))?;
    if code != 0 {
        let message = value
            .get("error_msg")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        return Err(TiebaError::Api { code, message });
    }
    Ok(())
}

/// protobuf 通道请求头（Host 由 reqwest 按 URL 自动补齐）。
fn proto_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x_bd_data_type", HeaderValue::from_static("protobuf"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(PROTO_CONTENT_TYPE));
    headers
}

/// 构造 protobuf 通道的 multipart 请求体：仅一个文件部件（字段名 `data`、文件名 `file`），
/// 部件不带 Content-Type。
pub fn build_proto_body(boundary: &str, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(data.len() + 128);
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        b"Content-Disposition: form-data; name=\"data\"; filename=\"file\"\r\n\r\n",
    );
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

/// App 表单通道请求构造：补 `_client_type=2` 与 `_client_version=LATEST_VERSION`，
/// 用 App 盐计算签名追加为最后一个字段 `sign`，再整体按
/// `application/x-www-form-urlencoded` 编码（签名基于原始值计算，编码只发生在发送前）。
pub fn sign_and_encode(form: &[(String, String)]) -> Vec<u8> {
    let mut pairs = form.to_vec();
    pairs.push(("_client_type".to_owned(), CLIENT_TYPE_ANDROID.to_string()));
    pairs.push(("_client_version".to_owned(), LATEST_VERSION.to_owned()));
    let signed = sign_app(&pairs);

    let encoded: String = signed
        .iter()
        .fold(Serializer::new(String::new()), |mut ser, (k, v)| {
            ser.append_pair(k, v);
            ser
        })
        .finish();
    encoded.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::TiebaError;
    use serde_json::json;

    #[test]
    fn multipart体格式正确() {
        let body = build_proto_body("B", &[0x01, 0x02, 0x03]);
        assert_eq!(
            String::from_utf8_lossy(&body),
            "--B\r\n\
             Content-Disposition: form-data; name=\"data\"; filename=\"file\"\r\n\
             \r\n\
             \u{01}\u{02}\u{03}\r\n\
             --B--\r\n"
        );
    }

    #[test]
    fn content_type与boundary一致() {
        // 两者只能各自写成静态串，用测试保证不会改了一个忘了另一个
        assert!(PROTO_CONTENT_TYPE.ends_with(PROTO_BOUNDARY));
        assert_eq!(proto_headers()[CONTENT_TYPE], PROTO_CONTENT_TYPE);
        assert_eq!(proto_headers()["x_bd_data_type"], "protobuf");
    }

    #[test]
    fn 表单编码且sign在最后() {
        let form = vec![
            ("kw".to_owned(), "csgo".to_owned()),
            ("pn".to_owned(), "1".to_owned()),
        ];
        let body = String::from_utf8(sign_and_encode(&form)).unwrap();
        // 期望值由独立实现（Node crypto）预先算出
        assert_eq!(
            body,
            "kw=csgo&pn=1&_client_type=2&_client_version=22.15.1.0&sign=40bb96878771cdf24f93881c91e5bca9"
        );
    }

    #[test]
    fn 表单值发送时做url转义() {
        // 签名用原始值，但发送编码必须转义空格等字符。
        let form = vec![("kw".to_owned(), "a b".to_owned())];
        let body = String::from_utf8(sign_and_encode(&form)).unwrap();
        assert!(body.starts_with("kw=a+b&"));
        assert!(!body.contains("a b"));
    }

    #[test]
    fn 业务错误码是数字() {
        let err = check_app_error(&json!({"error_code": 4, "error_msg": "吧不存在"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 4, .. }));
    }

    #[test]
    fn 业务错误码是数字字符串() {
        let err =
            check_app_error(&json!({"error_code": "4", "error_msg": "吧不存在"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 4, .. }));
        assert!(check_app_error(&json!({"error_code": "0"})).is_ok());
        assert!(check_app_error(&json!({"error_code": 0})).is_ok());
    }

    #[test]
    fn 缺少错误码视为成功() {
        assert!(check_app_error(&json!({})).is_ok());
        assert!(check_app_error(&json!({"error_code": null})).is_ok());
    }

    #[test]
    fn 错误码无法识别是响应异常() {
        let err = check_app_error(&json!({"error_code": "abc"})).unwrap_err();
        assert!(matches!(err, TiebaError::Decode(_)));
    }
}
