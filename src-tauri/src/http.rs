//! 贴吧 HTTP 客户端：protobuf、App 表单、App 主机网页签名表单、hybrid/pc、web 五条业务通道，
//! 外加 App 表单主机的 multipart 通道（[`ApiClient::app_multipart`]，图片上传用）
//! 与两条辅助通道：任意 URL 的字节下载（[`ApiClient::get_bytes`]）与 passport 通道
//! （[`ApiClient::passport_get`，只供扫码登录使用）。
//!
//! 请求构造与响应解析拆成纯函数便于单测；发送函数只管发出去并解析 JSON。
//! 日志只记录路径、cmd、字节数，绝不输出 BDUSS / STOKEN / tbs 等凭据。
//! 请求格式移植自 aiotieba `core/http.py`（The Unlicense）：
//! - protobuf 通道：multipart 单文件部件；
//! - App 表单通道：APP 盐签名 + urlencoded；
//! - App 表单通道的移动端请求头形态：同上，但换贴吧 App 内嵌 WebView 的 UA 与 hybrid 页面头，
//!   BDUSS 与 STOKEN 同时进 Cookie（对照 TiebaDesktop `run_post_api(use_mobile_header=True)`，点赞用）；
//! - App multipart 通道：`tiebac.baidu.com` + APP 盐签名的文本字段 + 文件部件
//!   （对照 Oolong `MultipartFormBody`，图片上传用）；
//! - App 主机网页签名表单通道：`tiebac.baidu.com` + PC 盐签名表单 + Cookie
//!   （aiotieba 的写操作——点赞、关注、签到、拉黑——都走 `pack_web_sign_form_request`）；
//! - hybrid/pc 通道：`tieba.baidu.com` + PC 盐签名（GET 查询串 / POST 表单）+ Cookie；
//! - web 通道：`tieba.baidu.com` 无签名 GET + Cookie。
//!
//! Cookie 不引入 cookie jar，由 [`cookie_header`] 按主机手工构造：
//! BDUSS 域为 `baidu.com`（其子域都带），STOKEN 域为 `tieba.baidu.com`。

use std::time::Duration;

use bytes::Bytes;
use reqwest::Response;
use reqwest::header::{
    ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, COOKIE, HeaderMap, HeaderValue, LOCATION, REFERER,
    SET_COOKIE,
};
use reqwest::redirect::Policy;
use serde_json::Value;
use url::Url;
use url::form_urlencoded::Serializer;

use crate::consts::{
    APP_BASE_HOST, CLIENT_TYPE_ANDROID, CLIENT_TYPE_PC, LATEST_VERSION, MOBILE_USER_AGENT,
    PASSPORT_HOST, PC_SALT, USER_AGENT, WEB_BASE_HOST,
};
use crate::error::TiebaError;
use crate::net;
use crate::session::Credentials;
use crate::sign::{compute_sign, sign_app};

/// protobuf 通道使用的 multipart 边界（服务端不校验边界内容，固定值即可，与 aiotieba 一致）。
const PROTO_BOUNDARY: &str = "-*endfield-";
/// 与 [`PROTO_BOUNDARY`] 对应的 Content-Type（`HeaderValue::from_static` 需要静态串，无法拼接）。
const PROTO_CONTENT_TYPE: &str = "multipart/form-data; boundary=-*endfield-";

/// 单个响应体的字节上限。帖子列表 / 详情页远小于此值，超限说明服务端行为异常。
const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;

/// 最多跟随几跳重定向。
const MAX_REDIRECTS: usize = 3;

/// web 通道手动跟随的重定向上限。
const WEB_MAX_REDIRECTS: usize = 2;

/// App multipart 通道（图片上传）的单次请求超时：客户端默认的 15 秒是按接口调用定的，
/// 上传大图不够用。
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(60);

/// hybrid 通道的请求方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HybridMethod {
    /// 参数经 PC 盐签名后拼进查询串。
    Get,
    /// 参数经 PC 盐签名后作为 urlencoded 表单体。
    Post,
}

/// 贴吧 API 客户端，持有可复用的底层 HTTP 连接池。
#[derive(Clone)]
pub struct ApiClient {
    client: reqwest::Client,
}

impl ApiClient {
    /// 创建客户端：统一 UA、总超时 15s、连接超时 8s、gzip 自动解压（由 `gzip` feature 开启）、
    /// 仅跟随同协议同主机的重定向。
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

    /// protobuf 通道：`POST {tiebac.baidu.com}{path}?cmd={cmd}`，multipart 单文件部件，
    /// 请求头 `x_bd_data_type: protobuf`，响应体即 protobuf 字节，无需 sign。
    pub async fn proto(
        &self,
        cmd: u32,
        path: &str,
        req_bytes: Vec<u8>,
    ) -> Result<Bytes, TiebaError> {
        let mut url = api_url(APP_BASE_HOST, path)?;
        url.query_pairs_mut().append_pair("cmd", &cmd.to_string());
        let body = build_proto_body(PROTO_BOUNDARY, &req_bytes);

        log::debug!(
            "proto 请求 path={path} cmd={cmd} 请求体 {} 字节",
            body.len()
        );

        let response = self
            .client
            .post(url)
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

    /// App 表单通道：`tiebac.baidu.com` + APP 盐签名，urlencoded 表单 POST，解析 JSON。
    /// 公共参数 `_client_type` / `_client_version` 仅在调用方没传时补默认值。
    pub async fn app_form(
        &self,
        path: &str,
        form: &[(String, String)],
    ) -> Result<Value, TiebaError> {
        let body = sign_and_encode(form);
        let url = app_url(path)?;

        log::debug!("form 请求 path={path} 表单 {} 字节", body.len());

        let value = self.post_form(&url, body, &HeaderMap::new()).await?;
        check_app_error(&value)?;
        Ok(value)
    }

    /// App 表单主机的 multipart 通道：文本字段的补参与签名同 [`Self::app_form`]
    /// （`sign` 是最后一个文本部件），后跟一个文件部件。目前只有图片上传
    /// （`/c/s/uploadPicture`）在用，请求体对照 Oolong `MultipartFormBody`。
    /// 上传可能有好几 MB，单独放宽超时。
    pub async fn app_multipart(
        &self,
        path: &str,
        form: &[(String, String)],
        file_field: &str,
        file: &[u8],
    ) -> Result<Value, TiebaError> {
        let body = build_multipart_body(UPLOAD_BOUNDARY, &sign_app_fields(form), file_field, file);
        let url = app_url(path)?;

        log::debug!(
            "multipart 请求 path={path} 表单 {} 字段 请求体 {} 字节",
            form.len(),
            body.len()
        );

        let response = self
            .client
            .post(url)
            .header(CONTENT_TYPE, UPLOAD_CONTENT_TYPE)
            .timeout(UPLOAD_TIMEOUT)
            .body(body)
            .send()
            .await?;
        let value = parse_json_body(read_body(response).await?)?;
        check_app_error(&value)?;
        Ok(value)
    }

    /// App 表单通道的移动端请求头形态（对照 TiebaDesktop
    /// `request_mgr.run_post_api(use_mobile_header=True, host_type=2)`）：主机、签名与编码同
    /// [`Self::app_form`]，但请求头换成贴吧 App 内嵌 WebView 的 UA 与 hybrid 页面头
    /// （[`mobile_headers`]），并把登录凭据同时放进 Cookie。目前只有点赞在用。
    pub async fn app_form_mobile(
        &self,
        path: &str,
        form: &[(String, String)],
        creds: Option<&Credentials>,
    ) -> Result<Value, TiebaError> {
        let body = sign_and_encode(form);
        let url = app_url(path)?;

        log::debug!(
            "移动端请求头形态表单请求 path={path} 表单 {} 字节",
            body.len()
        );

        let value = self.post_form(&url, body, &mobile_headers(creds)?).await?;
        check_app_error(&value)?;
        Ok(value)
    }

    /// App 主机上的网页签名表单通道：`tiebac.baidu.com`，参数补 `_client_type=20` 后用 PC 盐签名，
    /// urlencoded 表单 POST，凭据走 Cookie（主机不是 `tieba.baidu.com`，所以只带 BDUSS）。
    /// 对照 aiotieba `core/http.py` 的 `pack_web_sign_form_request`；`referer` 按参考库的用法可选。
    /// 错误形态 `error_code` / `no` 两种都认。
    pub async fn app_web_form(
        &self,
        path: &str,
        form: &[(String, String)],
        creds: Option<&Credentials>,
        referer: Option<&str>,
    ) -> Result<Value, TiebaError> {
        let signed = hybrid_signed_params(form, HybridMethod::Post);
        let url = app_url(path)?;
        // Cookie 按实际请求的主机计算，而不是按常量主机名
        let cookie = cookie_header(creds, url.host_str().unwrap_or_default());
        let headers = web_headers(&cookie, referer)?;

        log::debug!("app_web_form 请求 path={path} 表单 {} 组", signed.len());

        let body = encode_pairs(&signed).into_bytes();
        let value = self.post_form(&url, body, &headers).await?;
        check_json_error(&value)?;
        Ok(value)
    }

    /// hybrid / pc 通道：`tieba.baidu.com`，参数补默认值（GET：`subapp_type=pc` +
    /// `_client_type=20`；POST：仅 `_client_type=20`）后用 PC 盐签名；
    /// GET 走查询串，POST 走 urlencoded 表单；携带 Cookie 与可选 Referer。
    /// 错误形态 `error_code` / `no` 两种都认。
    pub async fn hybrid(
        &self,
        path: &str,
        params: &[(String, String)],
        method: HybridMethod,
        creds: Option<&Credentials>,
        referer: Option<&str>,
    ) -> Result<Value, TiebaError> {
        let signed = hybrid_signed_params(params, method);
        let mut url = web_url(path)?;
        // Cookie 按实际请求的主机计算，而不是按常量主机名
        let cookie = cookie_header(creds, url.host_str().unwrap_or_default());
        let headers = web_headers(&cookie, referer)?;

        log::debug!(
            "hybrid 请求 path={path} method={method:?} 参数 {} 组",
            signed.len()
        );

        let value = match method {
            HybridMethod::Get => {
                url.query_pairs_mut()
                    .extend_pairs(signed.iter().map(|(k, v)| (k.as_str(), v.as_str())));
                self.get_query(&url, &headers).await?
            }
            HybridMethod::Post => {
                let body = encode_pairs(&signed).into_bytes();
                self.post_form(&url, body, &headers).await?
            }
        };
        check_json_error(&value)?;
        Ok(value)
    }

    /// web 通道：`tieba.baidu.com` 无签名 GET，参数进查询串，携带 Cookie。
    /// 错误形态 `error_code` / `no` 两种都认。
    ///
    /// 百度部分 web 端点（如 `fnameShareApi`）在 https 上会对非白名单 UA 返回
    /// 同主机 https→http 的 301，这里手动跟随：游客请求（无 Cookie）允许降级跟随，
    /// 带凭据的请求拒绝降级（凭据不得进入明文 HTTP）。
    pub async fn web_get(
        &self,
        path: &str,
        params: &[(String, String)],
        creds: Option<&Credentials>,
    ) -> Result<Value, TiebaError> {
        let mut url = web_url(path)?;
        url.query_pairs_mut()
            .extend_pairs(params.iter().map(|(k, v)| (k.as_str(), v.as_str())));

        log::debug!("web 请求 path={path} 参数 {} 组", params.len());

        for _hop in 0..WEB_MAX_REDIRECTS {
            // 每一跳都按实际请求的主机重新算 Cookie，不依赖「重定向只允许同主机」这个前提
            let cookie = cookie_header(creds, url.host_str().unwrap_or_default());
            let response = self
                .client
                .get(url.clone())
                .headers(web_headers(&cookie, None)?)
                .send()
                .await?;
            if !response.status().is_redirection() {
                let value = parse_json_body(read_body(response).await?)?;
                check_json_error(&value)?;
                return Ok(value);
            }
            let status = response.status();
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| TiebaError::Decode(format!("重定向缺少 Location ({status})")))?;
            url = web_redirect_target(&url, location, !cookie.is_empty())?;
        }
        Err(TiebaError::Decode("web 通道重定向次数过多".to_owned()))
    }

    /// 下载任意（非常量）URL 的字节内容，供二维码图等使用。
    /// 必须先过 [`net::validate_url`]，再 GET。
    pub async fn get_bytes(&self, raw_url: &str) -> Result<Bytes, TiebaError> {
        let url = net::validate_url(raw_url)?;
        let response = self.client.get(url).send().await?;
        let bytes = read_body(response).await?;
        log::debug!("bytes 下载 {} 字节", bytes.len());
        Ok(bytes)
    }

    /// passport 通道：`passport.baidu.com` 常量主机上的 GET，只供扫码登录使用。
    ///
    /// `path_and_query` 以单个 `/` 开头，主机固定；`label` 只用于日志——**绝不记录路径与查询串**，
    /// 因为换取凭据那一步的查询串里有 BDUSS。原样返回响应文本与全部 `Set-Cookie`，不做业务判断。
    /// `timeout` 为 `Some` 时覆盖客户端的默认总超时（长轮询需要等得更久）。
    pub async fn passport_get(
        &self,
        path_and_query: &str,
        cookie: &[(String, String)],
        label: &str,
        timeout: Option<Duration>,
    ) -> Result<PassportResponse, TiebaError> {
        let url = passport_url(path_and_query)?;
        log::debug!("passport 请求 {label}");
        let mut request = self
            .client
            .get(url)
            .header(REFERER, "https://tieba.baidu.com/")
            .header(ACCEPT, "*/*");
        if let Some(timeout) = timeout {
            request = request.timeout(timeout);
        }
        if let Some(cookie) = passport_cookie(cookie)? {
            request = request.header(COOKIE, cookie);
        }
        let response = request.send().await?;
        let status = response.status();
        let set_cookies = response
            .headers()
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok().map(str::to_owned))
            .collect();
        let text = String::from_utf8_lossy(&read_body(response).await?).into_owned();
        log::debug!("passport 响应 {label} {status} {} 字符", text.len());
        Ok(PassportResponse { text, set_cookies })
    }

    /// POST urlencoded 表单并解析 JSON 响应，只管发送与解析，不管签名与补参。
    async fn post_form(
        &self,
        url: &Url,
        body: Vec<u8>,
        extra_headers: &HeaderMap,
    ) -> Result<Value, TiebaError> {
        let response = self
            .client
            .post(url.clone())
            .headers(extra_headers.clone())
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await?;
        parse_json_body(read_body(response).await?)
    }

    /// GET 查询串请求并解析 JSON 响应，只管发送与解析，不管签名与补参。
    async fn get_query(&self, url: &Url, extra_headers: &HeaderMap) -> Result<Value, TiebaError> {
        let response = self
            .client
            .get(url.clone())
            .headers(extra_headers.clone())
            .send()
            .await?;
        parse_json_body(read_body(response).await?)
    }
}

/// 只跟随"同一 scheme + 同一主机 + 同一端口"的重定向，最多 [`MAX_REDIRECTS`] 跳。
/// 其余重定向不跟随，响应原样交给调用方，由 [`read_body`] 判为异常——
/// 带凭据的请求不应被引导到别的主机。
fn redirect_policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            return attempt.error("重定向次数过多");
        }
        let target = attempt.url();
        let same_host = attempt.previous().first().is_some_and(|from| {
            from.scheme() == target.scheme()
                && from.host_str() == target.host_str()
                && from.port_or_known_default() == target.port_or_known_default()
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

/// 把 JSON 响应体字节解析为 `Value`。风控等情况会返回 HTML 页面，
/// 解析失败归为响应异常而不是网络错误。
fn parse_json_body(bytes: Bytes) -> Result<Value, TiebaError> {
    serde_json::from_slice(&bytes).map_err(|err| TiebaError::Decode(format!("JSON: {err}")))
}

/// 常量接口主机 + 路径拼成请求 URL。
///
/// `path` 必须是以单个 `/` 开头的路径：`@host/x`、`//host/x`、`/\host/x` 这类写法
/// 在 URL 语法里会替换掉主机，凭据会被发往别处。解析后再核对一次主机，不靠字符串前缀硬扛。
fn api_url(host: &str, path: &str) -> Result<Url, TiebaError> {
    let is_plain_path =
        path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\");
    if !is_plain_path {
        return Err(TiebaError::InvalidInput(
            "接口路径必须以单个 / 开头".to_owned(),
        ));
    }
    let url = Url::parse(&format!("https://{host}{path}"))
        .map_err(|err| TiebaError::InvalidInput(format!("构造请求 URL 失败: {err}")))?;
    if url.host_str() != Some(host) {
        return Err(TiebaError::InvalidInput(
            "接口路径改变了请求主机".to_owned(),
        ));
    }
    Ok(url)
}

/// App 通道主机 + 路径（`tiebac.baidu.com`）。
fn app_url(path: &str) -> Result<Url, TiebaError> {
    api_url(APP_BASE_HOST, path)
}

/// hybrid / web 通道主机 + 路径（`tieba.baidu.com`）。
fn web_url(path: &str) -> Result<Url, TiebaError> {
    api_url(WEB_BASE_HOST, path)
}

/// passport 通道主机 + 路径（`passport.baidu.com`，含查询串）。
fn passport_url(path_and_query: &str) -> Result<Url, TiebaError> {
    api_url(PASSPORT_HOST, path_and_query)
}

/// passport 通道的响应：正文文本与全部 `Set-Cookie`（原样，未解析）。
pub struct PassportResponse {
    /// 响应正文。
    pub text: String,
    /// 每个响应的 `Set-Cookie` 头各一项。
    pub set_cookies: Vec<String>,
}

/// 把 Cookie 名值对拼成 passport 通道的请求头：每一段都必须是「可见 ASCII 且不含
/// `;` `"` `\\` `,`」的 token，防止分隔符与控制字符混进头部。空列表返回 `None`（不带 Cookie 头）。
pub fn passport_cookie(pairs: &[(String, String)]) -> Result<Option<String>, TiebaError> {
    if pairs.is_empty() {
        return Ok(None);
    }
    let mut parts = Vec::with_capacity(pairs.len());
    for (name, value) in pairs {
        if !is_cookie_token(name) || !is_cookie_token(value) {
            return Err(TiebaError::InvalidInput("Cookie 名值不合法".to_owned()));
        }
        parts.push(format!("{name}={value}"));
    }
    Ok(Some(parts.join("; ")))
}

/// 是否是可以原样放进 Cookie 头的 token（非空、可见 ASCII、不含 Cookie 分隔符）。
fn is_cookie_token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b';' | b'"' | b'\\' | b','))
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

/// 检查 web 通道 JSON 响应里的业务错误码（`no` / `error` 形态，
/// 见 aiotieba `api/get_fid` 与 `api/search_global`）。
pub fn check_web_error(value: &Value) -> Result<(), TiebaError> {
    let Some(raw) = value.get("no") else {
        return Ok(());
    };
    if raw.is_null() {
        return Ok(());
    }
    let code = raw
        .as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("no 无法识别: {raw}")))?;
    if code != 0 {
        let message = value
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        return Err(TiebaError::Api { code, message });
    }
    Ok(())
}

/// 统一的 JSON 错误判断：同时识别 `error_code` / `error_msg` 与 `no` / `error`
/// 两种形态，任一非 0 即为业务错误；两者都缺失视为成功。
pub fn check_json_error(value: &Value) -> Result<(), TiebaError> {
    check_app_error(value)?;
    check_web_error(value)
}

/// protobuf 通道请求头（Host 由 reqwest 按 URL 自动补齐）。
fn proto_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x_bd_data_type", HeaderValue::from_static("protobuf"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(PROTO_CONTENT_TYPE));
    headers
}

/// 移动端请求头形态的请求头与 Cookie（对照 TiebaDesktop `consts.http_header_android` 与
/// `run_post_api` 的 `{'BDUSS': bduss, 'STOKEN': stoken}`；`Accept-Encoding` 由 gzip 特性自行协商）。
/// 游客（`creds` 为 `None`）不带 Cookie。
fn mobile_headers(creds: Option<&Credentials>) -> Result<HeaderMap, TiebaError> {
    let mut headers = HeaderMap::new();
    // 请求头名用 reqwest 的常量；`crate::consts::USER_AGENT` 只是 UA 的字符串值
    headers.insert(
        reqwest::header::USER_AGENT,
        HeaderValue::from_static(MOBILE_USER_AGENT),
    );
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/json, text/plain, */*"),
    );
    headers.insert(
        "x-requested-with",
        HeaderValue::from_static("XMLHttpRequest"),
    );
    // 自定义头名必须全小写：`insert("静态串")` 走 `HeaderName::from_static`，遇到大写会 panic
    headers.insert("subapp-type", HeaderValue::from_static("hybrid"));
    headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
    headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
    headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
    headers.insert(
        ACCEPT_LANGUAGE,
        HeaderValue::from_static("zh-CN,zh;q=0.9,en-US;q=0.8,en;q=0.7"),
    );
    if let Some(creds) = creds {
        // 只给同一台主机上的这个通道用：表单里本来就带着同样的凭据，Cookie 里多带一份不扩大范围
        let cookie = HeaderValue::from_str(&mobile_cookie(creds))
            .map_err(|_| TiebaError::InvalidInput("Cookie 头不合法".to_owned()))?;
        headers.insert(COOKIE, cookie);
    }
    Ok(headers)
}

/// 移动端请求头形态的 Cookie：`BDUSS=…; STOKEN=…`（没有 STOKEN 时只带 BDUSS）。
pub fn mobile_cookie(creds: &Credentials) -> String {
    match creds.stoken() {
        Some(stoken) => format!("BDUSS={}; STOKEN={stoken}", creds.bduss()),
        None => format!("BDUSS={}", creds.bduss()),
    }
}

/// web 通道请求头：Cookie（为空则不带）与可选 Referer。
fn web_headers(cookie: &str, referer: Option<&str>) -> Result<HeaderMap, TiebaError> {
    let mut headers = HeaderMap::new();
    if !cookie.is_empty() {
        let value = HeaderValue::from_str(cookie)
            .map_err(|_| TiebaError::InvalidInput("Cookie 头不合法".to_owned()))?;
        headers.insert(COOKIE, value);
    }
    if let Some(referer) = referer {
        let value = HeaderValue::from_str(referer)
            .map_err(|_| TiebaError::InvalidInput("Referer 头不合法".to_owned()))?;
        headers.insert(REFERER, value);
    }
    Ok(headers)
}

/// 判断 web 通道重定向是否跟随（纯函数）：
/// 仅允许同主机且同端口（scheme 可以变，服务端会把部分端点从 https 引到 http）；
/// 带凭据（`has_cookie`）时拒绝降级到非 https——凭据不得进入明文 HTTP。
/// 返回解析（含相对 Location 拼接）后的目标 URL。
fn web_redirect_target(current: &Url, location: &str, has_cookie: bool) -> Result<Url, TiebaError> {
    let target = current
        .join(location)
        .map_err(|_| TiebaError::Decode("重定向 Location 无法解析".to_owned()))?;
    // `port()` 对协议默认端口返回 None，https→http 的默认端口之间不会误判为换端口
    if target.host_str() != current.host_str() || target.port() != current.port() {
        return Err(TiebaError::Decode(
            "未跟随的重定向（跨主机或端口）".to_owned(),
        ));
    }
    if has_cookie && target.scheme() != "https" {
        return Err(TiebaError::Decode(
            "带凭据的请求拒绝降级到非 https 的重定向".to_owned(),
        ));
    }
    Ok(target)
}

/// 按 key 查找参数是否已存在。
fn has_key(pairs: &[(String, String)], key: &str) -> bool {
    pairs.iter().any(|(k, _)| k == key)
}

/// 调用方没传 `key` 时补默认值；传了则保持原值原顺序。
fn with_default(pairs: &[(String, String)], key: &str, default: &str) -> Vec<(String, String)> {
    let mut out = pairs.to_vec();
    if !has_key(pairs, key) {
        out.push((key.to_owned(), default.to_owned()));
    }
    out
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

/// 把参数对按 `application/x-www-form-urlencoded` 编码（不做签名）。
pub fn encode_pairs(pairs: &[(String, String)]) -> String {
    pairs
        .iter()
        .fold(Serializer::new(String::new()), |mut ser, (k, v)| {
            ser.append_pair(k, v);
            ser
        })
        .finish()
}

/// 调用方没传时补 `_client_type=2` 与 `_client_version=LATEST_VERSION`，
/// 再用 App 盐计算签名追加为最后一个字段 `sign`（签名基于原始值计算）。
/// App 表单通道（urlencoded）与 App multipart 通道共用。
pub fn sign_app_fields(form: &[(String, String)]) -> Vec<(String, String)> {
    let pairs = with_default(form, "_client_type", &CLIENT_TYPE_ANDROID.to_string());
    let pairs = with_default(&pairs, "_client_version", LATEST_VERSION);
    sign_app(&pairs)
}

/// App 表单通道请求构造：补参与签名见 [`sign_app_fields`]，
/// 再整体按 `application/x-www-form-urlencoded` 编码（编码只发生在发送前）。
pub fn sign_and_encode(form: &[(String, String)]) -> Vec<u8> {
    encode_pairs(&sign_app_fields(form)).into_bytes()
}

/// App multipart 通道使用的边界（照搬 Oolong `MultipartFormBody.BOUNDARY`，服务端不校验边界内容）。
const UPLOAD_BOUNDARY: &str = "--------7da3d81520810*";
/// 与 [`UPLOAD_BOUNDARY`] 对应的 Content-Type（`HeaderValue::from_static` 需要静态串，无法拼接）。
const UPLOAD_CONTENT_TYPE: &str = "multipart/form-data; boundary=--------7da3d81520810*";

/// 构造 App multipart 通道的请求体：每个文本字段一个部件（不带 Content-Type），
/// 随后是名为 `file_field`、文件名 `file` 的文件部件，最后是结束边界
/// （对照 Oolong `MultipartFormBody`）。
pub fn build_multipart_body(
    boundary: &str,
    fields: &[(String, String)],
    file_field: &str,
    file: &[u8],
) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
        );
        body.extend_from_slice(value.as_bytes());
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"{file_field}\"; filename=\"file\"\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

/// hybrid 通道参数构造，最后追加 PC 盐签名字段 `sign`（与 aiotieba 一致：默认参数在前，sign 最后）。
/// - GET：调用方没传时补 `subapp_type=pc` 与 `_client_type=20`（对照 aiotieba `search_global`）；
/// - POST：只补 `_client_type=20`，不带 `subapp_type`（对照 aiotieba `pack_web_sign_form_request`）。
pub fn hybrid_signed_params(
    params: &[(String, String)],
    method: HybridMethod,
) -> Vec<(String, String)> {
    let pairs = match method {
        HybridMethod::Get => with_default(params, "subapp_type", "pc"),
        HybridMethod::Post => params.to_vec(),
    };
    let pairs = with_default(&pairs, "_client_type", &CLIENT_TYPE_PC.to_string());
    let mut signed = pairs;
    signed.push(("sign".to_owned(), compute_sign(&signed, PC_SALT)));
    signed
}

/// 按主机构造 Cookie 请求头。
///
/// - 非 `baidu.com` 及其子域：返回空串（不带任何 Cookie，凭据不出请求）；
/// - `baidu.com` 子域：带 BDUSS；
/// - `tieba.baidu.com`：再带 STOKEN（若有）。
///
/// 不引入 cookie jar；主机比较大小写不敏感（端口由 Url 层处理，不参与匹配）。
pub fn cookie_header(creds: Option<&Credentials>, host: &str) -> String {
    let Some(creds) = creds else {
        return String::new();
    };
    let host = host.to_ascii_lowercase();
    if host != "baidu.com" && !host.ends_with(".baidu.com") {
        return String::new();
    }
    let mut header = format!("BDUSS={}", creds.bduss());
    if host == WEB_BASE_HOST
        && let Some(stoken) = creds.stoken()
    {
        header.push_str(&format!("; STOKEN={stoken}"));
    }
    header
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::APP_SALT;
    use serde_json::json;

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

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
        let form = pairs(&[("kw", "csgo"), ("pn", "1")]);
        let body = String::from_utf8(sign_and_encode(&form)).expect("utf8");
        // 期望值由独立实现（Node crypto）预先算出
        assert_eq!(
            body,
            "kw=csgo&pn=1&_client_type=2&_client_version=22.15.1.0&sign=40bb96878771cdf24f93881c91e5bca9"
        );
    }

    #[test]
    fn 表单值发送时做url转义() {
        // 签名用原始值，但发送编码必须转义空格等字符。
        let form = pairs(&[("kw", "a b")]);
        let body = String::from_utf8(sign_and_encode(&form)).expect("utf8");
        assert!(body.starts_with("kw=a+b&"));
        assert!(!body.contains("a b"));
    }

    #[test]
    fn 调用方传过的公共参数不重复追加() {
        // login 等接口自带 _client_version（可能要旧版本号），不能再补一次默认值
        let form = pairs(&[("_client_version", "22.15.1.0"), ("bdusstoken", "FAKE")]);
        let body = String::from_utf8(sign_and_encode(&form)).expect("utf8");
        assert_eq!(body.matches("_client_version").count(), 1);
        assert!(body.contains("bdusstoken=FAKE"));
        // 没传的 _client_type 会补默认值
        assert_eq!(body.matches("_client_type").count(), 1);
    }

    #[test]
    fn with_default语义() {
        let base = pairs(&[("a", "1")]);
        let added = with_default(&base, "b", "2");
        assert_eq!(added, pairs(&[("a", "1"), ("b", "2")]));
        let kept = with_default(&base, "a", "9");
        assert_eq!(kept, pairs(&[("a", "1")]));
    }

    #[test]
    fn hybrid_get参数补pc默认并追加sign() {
        let params = pairs(&[("word", "键盘"), ("pn", "1")]);
        let signed = hybrid_signed_params(&params, HybridMethod::Get);
        assert_eq!(signed.last().expect("sign").0, "sign");
        // 顺序：调用方参数 → 默认参数 → sign
        let keys: Vec<&str> = signed.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            keys,
            vec!["word", "pn", "subapp_type", "_client_type", "sign"]
        );
        // 期望值由独立实现（Node crypto）预先算出：PC 盐、按 key 排序后的原值拼接
        assert_eq!(
            signed.last().expect("sign").1,
            "2fe698219eea4c874d3dba154eeaf991"
        );
        let params = pairs(&[("word", "csgo"), ("pn", "2")]);
        let signed = hybrid_signed_params(&params, HybridMethod::Get);
        assert_eq!(
            signed.last().expect("sign").1,
            "33b54493ee65d9c4cdc1b00608da48df"
        );
    }

    #[test]
    fn hybrid_post只补client_type不带subapp_type() {
        // 对照 aiotieba pack_web_sign_form_request：POST 只追加 _client_type=20
        let params = pairs(&[("word", "键盘"), ("pn", "1")]);
        let signed = hybrid_signed_params(&params, HybridMethod::Post);
        let keys: Vec<&str> = signed.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["word", "pn", "_client_type", "sign"]);
        // 期望值由独立实现（Node crypto）预先算出
        assert_eq!(
            signed.last().expect("sign").1,
            "dbd7496c350c2db4b5fe36c9a3eb7534"
        );
    }

    #[test]
    fn hybrid调用方传过默认参数时不重复() {
        let params = pairs(&[("subapp_type", "pc"), ("_client_type", "20")]);
        for method in [HybridMethod::Get, HybridMethod::Post] {
            let signed = hybrid_signed_params(&params, method);
            let count = signed.iter().filter(|(k, _)| k == "subapp_type").count();
            assert_eq!(count, 1, "{method:?}");
            let count = signed.iter().filter(|(k, _)| k == "_client_type").count();
            assert_eq!(count, 1, "{method:?}");
        }
    }

    /// `path` 只能是路径：任何会改变请求主机的写法都要被拒绝。
    #[test]
    fn 接口路径不能改变主机() {
        assert_eq!(
            app_url("/c/s/login").expect("url").host_str(),
            Some("tiebac.baidu.com")
        );
        assert_eq!(
            web_url("/f/x?a=1").expect("url").host_str(),
            Some("tieba.baidu.com")
        );
        for bad in [
            "@evil.com/x",
            "evil.com/x",
            ".evil.com/",
            "//evil.com/x",
            "/\\evil.com/x",
            "",
            "c/s/login",
        ] {
            let err = app_url(bad).expect_err("应拒绝");
            assert!(
                matches!(err, TiebaError::InvalidInput(_)),
                "{bad:?} 实际 {err}"
            );
            assert!(web_url(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn cookie主机匹配() {
        let creds = crate::session::test_support::fake_creds();
        // 非百度主机：不带 Cookie，不泄露凭据
        for host in [
            "example.com",
            "evil.baidu.com.evil.com",
            "notbaidu.com",
            "BAIDU.COM.attacker.io",
            "evil-baidu.com",
            "xbaidu.com",
            "baidu.com.evil.com",
            "tieba.baidu.com.evil.com",
            "tieba.baidu.com.", // 尾点：宁可丢登录态也不放宽
            "tieba.baidu.com:443",
            "", // 空主机
        ] {
            assert_eq!(
                cookie_header(Some(&creds), host),
                "",
                "主机 {host:?} 不应带 Cookie"
            );
        }
        // baidu.com 子域：只带 BDUSS
        assert_eq!(
            cookie_header(Some(&creds), "imgsrc.baidu.com"),
            "BDUSS=FAKE_BDUSS_FOR_TEST"
        );
        assert_eq!(
            cookie_header(Some(&creds), "BAIDU.COM"),
            "BDUSS=FAKE_BDUSS_FOR_TEST"
        );
        // tieba.baidu.com：BDUSS + STOKEN
        assert_eq!(
            cookie_header(Some(&creds), "tieba.baidu.com"),
            "BDUSS=FAKE_BDUSS_FOR_TEST; STOKEN=FAKE_STOKEN_FOR_TEST"
        );
        // 没 STOKEN 时 tieba.baidu.com 也只有 BDUSS
        let no_stoken =
            Credentials::new("FAKE_BDUSS_FOR_TEST".to_owned(), None).expect("合法测试凭据");
        assert_eq!(
            cookie_header(Some(&no_stoken), "tieba.baidu.com"),
            "BDUSS=FAKE_BDUSS_FOR_TEST"
        );
        // 游客：空
        assert_eq!(cookie_header(None, "tieba.baidu.com"), "");
    }

    /// 移动端请求头形态（TiebaDesktop 的写法）：BDUSS 与 STOKEN 同时进 Cookie，游客不带。
    #[test]
    fn 移动端请求头形态的cookie() {
        let creds = crate::session::test_support::fake_creds();
        let logged_in = mobile_headers(Some(&creds)).expect("请求头");
        assert_eq!(
            logged_in.get(COOKIE).and_then(|v| v.to_str().ok()),
            Some("BDUSS=FAKE_BDUSS_FOR_TEST; STOKEN=FAKE_STOKEN_FOR_TEST")
        );
        // UA 是移动端形态，不是常规的 `unitieba/<版本>`
        assert_eq!(
            logged_in
                .get(reqwest::header::USER_AGENT)
                .and_then(|v| v.to_str().ok()),
            Some(MOBILE_USER_AGENT)
        );
        assert_eq!(
            logged_in
                .get("subapp-type")
                .and_then(|value| value.to_str().ok()),
            Some("hybrid")
        );

        let no_stoken =
            Credentials::new("FAKE_BDUSS_FOR_TEST".to_owned(), None).expect("合法测试凭据");
        assert_eq!(mobile_cookie(&no_stoken), "BDUSS=FAKE_BDUSS_FOR_TEST");

        let guest = mobile_headers(None).expect("请求头");
        assert!(guest.get(COOKIE).is_none());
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

    #[test]
    fn web通道no错误形态() {
        let err = check_web_error(&json!({"no": 2, "error": "吧不存在"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 2, .. }));
        assert!(check_web_error(&json!({"no": 0, "error": ""})).is_ok());
        assert!(check_web_error(&json!({"no": "0"})).is_ok());
        assert!(check_web_error(&json!({"no": null})).is_ok());
        assert!(check_web_error(&json!({"data": {"fid": 1}})).is_ok());
    }

    #[test]
    fn check_json_error两种形态都认() {
        // error_code 形态
        let err = check_json_error(&json!({"error_code": 4, "error_msg": "x"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 4, .. }));
        // no 形态
        let err = check_json_error(&json!({"no": 2, "error": "y"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 2, .. }));
        // 两者都成功
        assert!(check_json_error(&json!({"error_code": 0, "no": 0})).is_ok());
        // 都缺失
        assert!(check_json_error(&json!({})).is_ok());
    }

    #[test]
    fn check_json_error优先认error_code() {
        // 两种形态同时出现时，error_code 为成功则继续看 no
        let err = check_json_error(&json!({"error_code": 0, "no": 3, "error": "z"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 3, .. }));
    }

    #[test]
    fn encode_pairs做url转义() {
        let encoded = encode_pairs(&pairs(&[("kw", "a b&c=d")]));
        assert_eq!(encoded, "kw=a+b%26c%3Dd");
    }

    #[test]
    fn web重定向跟随规则() {
        let https_url = Url::parse("https://tieba.baidu.com/f/x?fname=csgo").expect("url");
        // 同主机降级 + 游客：允许
        let target = web_redirect_target(
            &https_url,
            "http://tieba.baidu.com/f/x?fname=csgo&red_tag=u1",
            false,
        )
        .expect("应允许");
        assert_eq!(target.scheme(), "http");
        assert!(target.query().unwrap_or("").contains("red_tag"));
        // 同主机降级 + 带凭据：拒绝（凭据不得进明文 HTTP）
        let err = web_redirect_target(&https_url, "http://tieba.baidu.com/f/x", true).unwrap_err();
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
        assert!(!err.to_string().contains("FAKE"));
        // 跨主机：拒绝（无论是否带凭据）
        for has_cookie in [false, true] {
            let err = web_redirect_target(&https_url, "https://evil.example.com/x", has_cookie)
                .unwrap_err();
            assert!(matches!(err, TiebaError::Decode(_)));
        }
        // 相对 Location 按当前 URL 拼接
        let target = web_redirect_target(&https_url, "/f/y", true).expect("应允许");
        assert_eq!(target.as_str(), "https://tieba.baidu.com/f/y");
        // https 同主机（无降级）：带凭据也允许
        let target =
            web_redirect_target(&https_url, "https://tieba.baidu.com/f/z", true).expect("应允许");
        assert_eq!(target.scheme(), "https");
    }

    #[test]
    fn app_url与web主机正确() {
        let url = app_url("/c/s/login").expect("url");
        assert_eq!(url.host_str(), Some("tiebac.baidu.com"));
        let url = web_url("/f/commit/share/fnameShareApi").expect("url");
        assert_eq!(url.host_str(), Some("tieba.baidu.com"));
    }

    /// passport 通道：主机固定为 passport.baidu.com，路径与查询串原样保留，换主机被拒。
    #[test]
    fn passport通道主机固定且允许查询串() {
        let url = passport_url("/v2/api/getqrcode?lp=pc&qrloginfrom=p").expect("url");
        assert_eq!(url.host_str(), Some("passport.baidu.com"));
        assert_eq!(url.query(), Some("lp=pc&qrloginfrom=p"));
        assert!(passport_url("https://evil.example/x").is_err());
        assert!(passport_url("//evil.example/x").is_err());
    }

    /// Cookie 头由成对的合法 token 拼出；分隔符、控制字符、非 ASCII、空值一律拒绝。
    #[test]
    fn passport_cookie只接受合法token() {
        let pairs = vec![
            ("BAIDUID".to_owned(), "ABCDEF12:FG=1".to_owned()),
            ("token".to_owned(), "abc-123".to_owned()),
        ];
        assert_eq!(
            passport_cookie(&pairs).unwrap().as_deref(),
            Some("BAIDUID=ABCDEF12:FG=1; token=abc-123")
        );
        assert_eq!(passport_cookie(&[]).unwrap(), None);
        for bad in [
            "a;b".to_owned(),
            "a\"b".to_owned(),
            "a\\b".to_owned(),
            "a,b".to_owned(),
            "a b".to_owned(),
            "a\nb".to_owned(),
            "中文".to_owned(),
            String::new(),
        ] {
            assert!(
                passport_cookie(&[("k".to_owned(), bad.clone())]).is_err(),
                "{bad:?}"
            );
            assert!(
                passport_cookie(&[(bad.clone(), "v".to_owned())]).is_err(),
                "{bad:?}"
            );
        }
    }

    /// 带凭据请求的任何错误路径，错误文本都不得含 BDUSS / STOKEN 值。
    #[test]
    fn 错误路径不泄露凭据() {
        let creds = crate::session::test_support::fake_creds();
        // 服务端业务错误：错误文本只来自响应字段
        let err =
            check_json_error(&json!({"error_code": 4, "error_msg": "登录态失效"})).unwrap_err();
        assert!(!err.to_string().contains("FAKE_BDUSS_FOR_TEST"));
        assert!(!err.to_string().contains("FAKE_STOKEN_FOR_TEST"));
        // 合法 Cookie 原样进请求头
        let headers = web_headers(&cookie_header(Some(&creds), "tieba.baidu.com"), None)
            .expect("合法 cookie");
        assert_eq!(
            headers[COOKIE],
            "BDUSS=FAKE_BDUSS_FOR_TEST; STOKEN=FAKE_STOKEN_FOR_TEST"
        );
        // 头里混进了换行：拒绝，且错误信息不带内容
        for bad in ["BDUSS=FAKE\r\nX-Injected: 1", "BDUSS=FAKE\nSTOKEN=x"] {
            let err = web_headers(bad, None).unwrap_err();
            assert!(matches!(err, TiebaError::InvalidInput(_)), "实际 {err}");
            assert!(!err.to_string().contains("Injected"), "实际 {err}");
            assert!(!err.to_string().contains("STOKEN"), "实际 {err}");
        }
        // Referer 不合法时的错误信息不携带凭据
        let err = web_headers("", Some("\nbad")).unwrap_err();
        assert!(matches!(err, TiebaError::InvalidInput(_)));
        assert!(!err.to_string().contains("bad\n"), "实际 {err}");
    }

    #[test]
    fn web重定向不允许换端口() {
        let https_url = Url::parse("https://tieba.baidu.com/f/x").expect("url");
        let err =
            web_redirect_target(&https_url, "https://tieba.baidu.com:8443/f/x", false).unwrap_err();
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
        // 显式端口相同的仍可跟随
        let url = Url::parse("https://tieba.baidu.com:8443/f/x").expect("url");
        assert!(web_redirect_target(&url, "/f/y", true).is_ok());
    }

    /// 盐值与算法保持一致：App 盐签名期望值由独立实现预先算出。
    #[test]
    fn app盐与pc盐分开() {
        let form = pairs(&[("kw", "csgo")]);
        let app_sign = compute_sign(&form, APP_SALT);
        let pc_sign = compute_sign(&form, PC_SALT);
        assert_ne!(app_sign, pc_sign);
        assert_eq!(app_sign.len(), 32);
    }

    /// App 表单通道与 App multipart 通道共用同一套补参与签名。
    #[test]
    fn multipart通道与表单通道的签名一致() {
        let form = pairs(&[("kw", "csgo"), ("BDUSS", "FAKE_BDUSS_FOR_TEST")]);
        let signed = sign_app_fields(&form);
        assert_eq!(signed.last().expect("sign").0, "sign");
        assert_eq!(encode_pairs(&signed).as_bytes(), sign_and_encode(&form));
        // 调用方自己传了公共参数时保持原值
        let custom = pairs(&[("_client_type", "4"), ("kw", "csgo")]);
        assert_eq!(
            sign_app_fields(&custom)
                .iter()
                .find(|(k, _)| k == "_client_type")
                .map(|(_, v)| v.as_str()),
            Some("4")
        );
    }

    /// multipart 请求体：文本字段各一个部件，随后是文件部件，最后是结束边界
    /// （对照 Oolong `MultipartFormBody`）。
    #[test]
    fn multipart请求体格式() {
        let fields = pairs(&[("a", "1"), ("kw", "吧 名")]);
        let body = build_multipart_body(UPLOAD_BOUNDARY, &fields, "chunk", b"BIN");
        assert_eq!(
            String::from_utf8_lossy(&body),
            format!(
                "--{UPLOAD_BOUNDARY}\r\n\
                 Content-Disposition: form-data; name=\"a\"\r\n\
                 \r\n\
                 1\r\n\
                 --{UPLOAD_BOUNDARY}\r\n\
                 Content-Disposition: form-data; name=\"kw\"\r\n\
                 \r\n\
                 吧 名\r\n\
                 --{UPLOAD_BOUNDARY}\r\n\
                 Content-Disposition: form-data; name=\"chunk\"; filename=\"file\"\r\n\
                 \r\n\
                 BIN\r\n\
                 --{UPLOAD_BOUNDARY}--\r\n"
            )
        );
        // Content-Type 与边界一致
        assert!(UPLOAD_CONTENT_TYPE.ends_with(UPLOAD_BOUNDARY));
        assert_eq!(
            UPLOAD_CONTENT_TYPE,
            "multipart/form-data; boundary=--------7da3d81520810*"
        );
    }
}
