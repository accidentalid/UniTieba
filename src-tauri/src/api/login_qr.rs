//! 扫码登录：百度账号的网页二维码登录流程。
//!
//! **来源与许可证**：移植自 NeoTieba（GPL-3.0，作者声明仅限非商业用途）：
//! - 参考库 `src/api/qr-login.ts`——各步 URL 构造与流程顺序；
//! - 参考库 `src/components/user/QRLoginPanel.vue`——轮询判定与响应解析
//!   （从 `stokenList` 里取贴吧域 STOKEN 等）。
//! 仅做语言适配（正则改为字符串定位、JSONP 与嵌套 JSON 显式解析、Cookie 只取名字值对），
//! 行为与参考实现一致。
//!
//! 流程：
//! 1. GET `passport.baidu.com/`，从 `Set-Cookie` 里取 `BAIDUID`，后续 passport 请求都带上；
//! 2. GET `/v2/api/getqrcode`，取二维码图地址 `imgurl` 与轮询用的 `sign`；
//! 3. GET `/v2/api/?getapi`，从单引号 JSON 里取 `token`
//!    （参考实现同样只在轮询时携带 BAIDUID、token 存而不用，这里保持一致）；
//! 4. 轮询 GET `/channel/unicast`（JSONP，**长轮询**：无人扫码时服务端挂住连接约 30 秒才返回
//!    `errno 1`；这一步单独放宽超时，正常情况下总是等服务端自己返回，见 [`UNICAST_TIMEOUT`]）：
//!    `channel_v` 字段内嵌一层 JSON，`status=1` 为已扫码待确认；`status=0` 且带非空 `v`
//!    时用户已确认，`v` 是一次性凭据；`errno -1` 视为二维码已失效（参考实现另靠
//!    120 次 × 5 秒计数强制刷新，见 [`QR_VALID_SECS`]）；
//! 5. GET `/v3/login/main/qrbdusslogin?...&bduss={一次性凭据}` 换取正式凭据：
//!    BDUSS 取 `Set-Cookie`（缺失时回退响应文本），STOKEN 取响应文本 `stokenList`
//!    里 `tb#` 开头的贴吧域值（`Set-Cookie` 里的 STOKEN 是 passport 域的，只作兜底）。
//!
//! 日志与错误信息绝不携带 sign / token / 一次性凭据 / `Set-Cookie` 原文：
//! 最后一步的查询串里有凭据，[`ApiClient::passport_get`] 的日志只记 label 与长度。

use std::fmt;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use url::form_urlencoded::Serializer;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Credentials;

/// 参考实现里写死的浏览器设备标识（占位值，非凭据）。
const DEV_GID: &str = "9E0F7FB-E8A6-45AE-B0AB-095DDDB59C42";
/// unicast 轮询用的 JSONP 回调名（参考实现原样）。
const UNICAST_CALLBACK: &str = "tangram_guid_1561776159383";
/// getqrcode 的路径与查询串（参考实现原样）。
const QRCODE_PATH: &str = "/v2/api/getqrcode?lp=pc&qrloginfrom=p";
/// 二维码预计有效秒数：参考实现轮询 120 次 × 5 秒后强制刷新二维码。
const QR_VALID_SECS: u64 = 600;
/// 建议的轮询间隔毫秒（参考实现 5 秒）。
const QR_POLL_INTERVAL_MS: u64 = 5000;
/// unicast 长轮询单次请求的超时：服务端无人扫码时挂住约 31 秒才返回（实测），
/// 留出余量让服务端先返回；只有服务端挂得比这还久才会真的超时。
const UNICAST_TIMEOUT: Duration = Duration::from_secs(45);

// ---- DTO（经 tauri-specta 导出为前端 TS 类型）----

/// 前端展示用的二维码视图。轮询所需的 `sign` / token / Cookie 留在 Rust 侧，不下发。
#[derive(Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QrLoginView {
    /// 二维码图片的 PNG 字节（前端转 Blob 或 data URL 展示）。
    pub image_png: Vec<u8>,
    /// 二维码预计有效秒数，超时后应重新调用 `qr_start` 换新码。
    pub valid_secs: u64,
    /// 建议的轮询间隔毫秒。
    pub poll_interval_ms: u64,
}

/// 扫码登录的轮询状态，留在 Rust 侧由命令层保管，不下发给前端。
///
/// 不派生 `Debug`：手写的脱敏实现只显示各段长度，即使被意外打印也不泄露内容。
pub struct QrPollState {
    /// getqrcode 返回的 `sign`（unicast 的 `channel_id`）。
    sign: String,
    /// getapi 返回的 `token`（与参考实现一致：存而不用）。
    token: String,
    /// passport 域 Cookie（仅 `BAIDUID`，参考实现后续请求只带它）。
    cookie: Vec<(String, String)>,
    /// 用户确认后 unicast 返回的一次性凭据 `v`，供 `qr_finish` 换取正式凭据。
    one_shot: Option<String>,
}

impl fmt::Debug for QrPollState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QrPollState")
            .field("sign_len", &self.sign.len())
            .field("token_len", &self.token.len())
            .field("cookie_len", &self.cookie.len())
            .field("one_shot_len", &self.one_shot.as_deref().map(str::len))
            .finish()
    }
}

/// 轮询一次 unicast 的结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum QrStatus {
    /// 尚无人扫码。
    Waiting,
    /// 已扫码，等待用户在手机上确认。
    Scanned,
    /// 用户已确认；一次性凭据已存入轮询状态，可调用 `qr_finish` 换取正式凭据。
    Confirmed,
    /// 服务端报告二维码已失效（channel 无效，实测 `errno -1` 立即返回），需要重新 `qr_start`。
    /// 整体有效时长仍以 `valid_secs` 为准，超时由调用方刷新。
    Expired,
}

// ---- 入口 ----

/// 开始扫码登录：取 `BAIDUID`、二维码图与 `sign`、`token`。
///
/// 返回给前端展示的 [`QrLoginView`]（PNG 字节 + 有效时长 + 轮询间隔），
/// 以及留在 Rust 侧的 [`QrPollState`]。
pub async fn qr_start(client: &ApiClient) -> Result<(QrLoginView, QrPollState), TiebaError> {
    // 1. passport 首页拿 BAIDUID
    let home = client.passport_get("/", &[], "qr首页", None).await?;
    let cookie = parse_set_cookie_values(&home.set_cookies)
        .into_iter()
        .filter(|(name, _)| name == "BAIDUID")
        .collect::<Vec<_>>();
    if find_cookie_value(&cookie, "BAIDUID").is_none() {
        return Err(TiebaError::Decode(
            "未从响应里取到 BAIDUID Cookie".to_owned(),
        ));
    }

    // 2. getqrcode：二维码图地址与 sign
    let qr = client
        .passport_get(QRCODE_PATH, &[], "getqrcode", None)
        .await?;
    let (imgurl, sign) = parse_qrcode_response(&qr.text)?;
    let png = client.get_bytes(&format!("https://{imgurl}")).await?;
    if png.is_empty() {
        return Err(TiebaError::Decode("二维码图片为空".to_owned()));
    }

    // 3. getapi：token（单引号 JSON）
    let ts = now_unix_secs()?;
    let token_response = client
        .passport_get(&build_getapi_path(ts), &cookie, "getapi", None)
        .await?;
    let token = parse_token_response(&token_response.text)?;

    let view = QrLoginView {
        image_png: png.to_vec(),
        valid_secs: QR_VALID_SECS,
        poll_interval_ms: QR_POLL_INTERVAL_MS,
    };
    let state = QrPollState {
        sign,
        token,
        cookie,
        one_shot: None,
    };
    Ok((view, state))
}

/// 轮询一次扫码状态。用户确认后，一次性凭据存入 `state`（不下发前端）。
///
/// `channel/unicast` 是长轮询：无人扫码时服务端挂住连接约 30 秒才返回 `errno 1`
/// （窗口内无事件）。这一步的单次超时放宽到 [`UNICAST_TIMEOUT`]，正常情况下总是等服务端返回；
/// 服务端挂得比预期更久造成的超时同样按等待扫码处理，连接失败等其余错误照常上报。
/// 所以无人扫码时一次 `qr_poll` 约需 30 秒才返回，调用方拿到结果后等
/// [`QrLoginView::poll_interval_ms`] 再发起下一次。
pub async fn qr_poll(client: &ApiClient, state: &mut QrPollState) -> Result<QrStatus, TiebaError> {
    let ts = now_unix_secs()?;
    let path = build_unicast_path(&state.sign, ts);
    let response = match client
        .passport_get(&path, &state.cookie, "unicast", Some(UNICAST_TIMEOUT))
        .await
    {
        Ok(response) => response,
        // 连接超时是网络不通，不算「窗口内无事件」
        Err(TiebaError::Network(err)) if err.is_timeout() && !err.is_connect() => {
            return Ok(QrStatus::Waiting);
        }
        Err(err) => return Err(err),
    };
    match parse_unicast(&response.text)? {
        UnicastOutcome::Waiting => Ok(QrStatus::Waiting),
        UnicastOutcome::Scanned => Ok(QrStatus::Scanned),
        UnicastOutcome::Expired => Ok(QrStatus::Expired),
        UnicastOutcome::Confirmed(one_shot) => {
            state.one_shot = Some(one_shot);
            Ok(QrStatus::Confirmed)
        }
    }
}

/// 用确认后的一次性凭据换取正式凭据（BDUSS / STOKEN），构造 [`Credentials`]。
pub async fn qr_finish(client: &ApiClient, state: &QrPollState) -> Result<Credentials, TiebaError> {
    let one_shot = state
        .one_shot
        .as_deref()
        .ok_or_else(|| TiebaError::InvalidInput("尚未确认扫码，缺少一次性凭据".to_owned()))?;
    let ts = now_unix_secs()?;
    let path = build_qrbdusslogin_path(one_shot, ts);
    let response = client
        .passport_get(&path, &state.cookie, "qrbdusslogin", None)
        .await?;
    let (bduss, stoken) = parse_login_response(&response.set_cookies, &response.text)?;
    Credentials::new(bduss, stoken)
}

// ---- 纯函数：URL 构造 ----

/// getapi 的路径与查询串（参考实现原样，仅时间戳变化）。
fn build_getapi_path(ts: u64) -> String {
    format!(
        "/v2/api/?getapi&token=&tpl=tb&subpro=&apiver=v3&tt={ts}&class=login&gid={DEV_GID}\
         &loginversion=v4&logintype=dialogLogin&traceid=&time={ts}&alg=v3"
    )
}

/// unicast 轮询的路径与查询串；`sign`（服务端数据）经 percent 编码。
fn build_unicast_path(sign: &str, ts: u64) -> String {
    let ts = ts.to_string();
    let query = Serializer::new(String::new())
        .append_pair("channel_id", sign)
        .append_pair("tpl", "mn")
        .append_pair("gid", DEV_GID)
        .append_pair("callback", UNICAST_CALLBACK)
        .append_pair("apiver", "v3")
        .append_pair("tt", &ts)
        .append_pair("_", &ts)
        .finish();
    format!("/channel/unicast?{query}")
}

/// `qrbdusslogin` 的路径与查询串；一次性凭据（服务端数据）经 percent 编码。
/// 返回值含凭据，调用方不得记日志。
fn build_qrbdusslogin_path(one_shot: &str, ts: u64) -> String {
    let ts = ts.to_string();
    let query = Serializer::new(String::new())
        .append_pair("v", &ts)
        .append_pair("bduss", one_shot)
        .append_pair("qrcode", "1")
        .append_pair("pl", "mn")
        .append_pair("apiver", "v3")
        .append_pair("tt", &ts)
        .append_pair("traceid", "")
        .finish();
    format!("/v3/login/main/qrbdusslogin?{query}")
}

/// 当前 Unix 秒。
fn now_unix_secs() -> Result<u64, TiebaError> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| TiebaError::Decode("系统时间早于 Unix 纪元".to_owned()))?
        .as_secs())
}

// ---- 纯函数：解析 ----

/// 从 `Set-Cookie` 头列表里取各 Cookie 的名字值对，忽略 expires / path / domain 等属性段。
/// 值以第一个 `=` 分隔（`BAIDUID=ABC:FG=1` 这类含 `=` 的值不截断）。
fn parse_set_cookie_values(set_cookies: &[String]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for header in set_cookies {
        let first = header.split(';').next().unwrap_or_default();
        let Some((name, value)) = first.split_once('=') else {
            continue;
        };
        let name = name.trim();
        let value = value.trim();
        if !name.is_empty() && !value.is_empty() {
            pairs.push((name.to_owned(), value.to_owned()));
        }
    }
    pairs
}

/// 按 Cookie 名查值。
fn find_cookie_value<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// 解析 getqrcode 响应：`imgurl`（二维码图地址，不含协议）与 `sign`。
fn parse_qrcode_response(text: &str) -> Result<(String, String), TiebaError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|err| TiebaError::Decode(format!("getqrcode 响应不是 JSON: {err}")))?;
    let imgurl = value
        .get("imgurl")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let sign = value
        .get("sign")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    match (imgurl, sign) {
        (Some(imgurl), Some(sign)) => Ok((imgurl.to_owned(), sign.to_owned())),
        _ => Err(TiebaError::Decode(
            "getqrcode 响应缺 imgurl 或 sign".to_owned(),
        )),
    }
}

/// 解析 getapi 响应：单引号 JSON，参考实现原样把单引号统一替换成双引号后解析，
/// 取 `data.token`（值里出现单引号时与参考实现同样会解析失败）。
fn parse_token_response(text: &str) -> Result<String, TiebaError> {
    let normalized = text.replace('\'', "\"");
    let value: Value = serde_json::from_str(&normalized)
        .map_err(|_| TiebaError::Decode("getapi 响应不是 JSON".to_owned()))?;
    value
        .get("data")
        .and_then(|data| data.get("token"))
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| TiebaError::Decode("getapi 响应缺 token".to_owned()))
}

/// 解开 JSONP 包装 `callback({...})` 取内层 JSON；裸 JSON 也能解析（宽容处理）。
fn unwrap_jsonp(text: &str) -> Result<Value, TiebaError> {
    if let (Some(start), Some(end)) = (text.find('('), text.rfind(')'))
        && start < end
        && let Ok(value) = serde_json::from_str(&text[start + 1..end])
    {
        return Ok(value);
    }
    serde_json::from_str(text)
        .map_err(|err| TiebaError::Decode(format!("JSONP/JSON 解析失败: {err}")))
}

/// unicast 响应的内部判定结果。
#[derive(Debug, Clone, PartialEq, Eq)]
enum UnicastOutcome {
    Waiting,
    Scanned,
    Expired,
    Confirmed(String),
}

/// 解析 unicast 轮询响应（JSONP，`channel_v` 内嵌一层 JSON）。
/// 实测（2026-12）：`errno 1` 是长轮询窗口内无事件（服务端挂住约 30 秒后返回），
/// 不是失效；`errno -1` 是 channel 无效（sign 错误或二维码已过期，服务端不挂连接直接返回）：
/// - `errno 1` 或其余无 `channel_v` 的响应 → 等待扫码（与参考实现把未命中正则一律当等待一致）；
/// - 其他非 0 `errno` → 已失效（需重新取码）；
/// - `channel_v` 内层 `status=1` → 已扫码待确认；
/// - 内层 `status=0` 且 `v` 非空 → 已确认（`v` 为一次性凭据）。
///
/// 二维码整体的有效期仍以 `valid_secs`（600 秒）为准，超时由调用方刷新（参考实现同款做法）。
fn parse_unicast(text: &str) -> Result<UnicastOutcome, TiebaError> {
    let value = unwrap_jsonp(text)?;
    match value.get("errno").and_then(Value::as_i64) {
        Some(1) => return Ok(UnicastOutcome::Waiting),
        Some(errno) if errno != 0 => return Ok(UnicastOutcome::Expired),
        _ => {}
    }
    let Some(channel_v) = value.get("channel_v").and_then(Value::as_str) else {
        return Ok(UnicastOutcome::Waiting);
    };
    let inner: Value = serde_json::from_str(channel_v)
        .map_err(|_| TiebaError::Decode("unicast channel_v 内容不是 JSON".to_owned()))?;
    match inner.get("status").and_then(Value::as_i64) {
        Some(1) => Ok(UnicastOutcome::Scanned),
        Some(0) => {
            let one_shot = inner.get("v").and_then(Value::as_str).unwrap_or_default();
            if one_shot.is_empty() {
                Ok(UnicastOutcome::Waiting)
            } else {
                Ok(UnicastOutcome::Confirmed(one_shot.to_owned()))
            }
        }
        _ => Ok(UnicastOutcome::Waiting),
    }
}

/// 取响应文本里 `"<key>": "<value>"` 的第一个值（值内不含转义引号，
/// 与参考实现的非贪婪正则语义一致）。不区分冒号后有无空格。
fn extract_quoted_value(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":");
    let start = text.find(&marker)? + marker.len();
    let rest = text[start..].trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

/// 取响应文本里 `"<key>": "<value>"` 的值并保留转义序列原样（用于 `stokenList`：
/// 值里含被转义的引号，需按 JSON 字符串规则匹配到第一个未转义的结尾引号）。
fn extract_escaped_value(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":");
    let start = text.find(&marker)? + marker.len();
    let rest = text[start..].trim_start().strip_prefix('"')?;
    let mut raw = String::new();
    let mut chars = rest.chars();
    let mut closed = false;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let next = chars.next()?;
                raw.push('\\');
                raw.push(next);
            }
            '"' => {
                closed = true;
                break;
            }
            other => raw.push(other),
        }
    }
    closed.then_some(raw)
}

/// 从 `qrbdusslogin` 响应文本里取贴吧域 STOKEN（移植参考实现的 stokenList 解析）：
/// 值形如 `["tb#xxx","pp#yyy",...]`，引号在原文里被转义为 `\&quot;` / `&quot;`；
/// `tb#` 前缀后面的是贴吧的 stoken，兜底取第一个「小写产品前缀 # 非空值」条目。
fn extract_stoken(text: &str) -> Option<String> {
    let raw = extract_escaped_value(text, "stokenList")?;
    // 与参考实现相同的转义还原顺序
    let decoded = raw
        .replace("\\&", "&") // JSONP 转义残留 \&quot; → &quot;
        .replace("&quot;", "\"") // HTML 转义引号还原
        .replace("\\\"", "\"") // JSON 转义引号还原
        .replace("\\'", "'")
        .replace('\'', "\""); // 单引号分隔的变体统一成双引号
    let entries: Vec<&str> = decoded
        .split('"')
        .flat_map(|part| part.split("quot;"))
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .collect();
    if let Some(entry) = entries.iter().find(|entry| entry.starts_with("tb#")) {
        return Some(entry[3..].to_owned());
    }
    entries.iter().find_map(|entry| {
        let (prefix, value) = entry.split_once('#')?;
        let is_prefix = !prefix.is_empty()
            && prefix
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        (!value.is_empty() && is_prefix).then(|| value.to_owned())
    })
}

/// 解析 `qrbdusslogin` 响应，得到正式凭据：
/// BDUSS 优先取 `Set-Cookie`（缺失时回退响应文本），STOKEN 优先取响应文本
/// `stokenList` 的贴吧域值（Set-Cookie 里的是 passport 域，只作兜底）。
fn parse_login_response(
    set_cookies: &[String],
    text: &str,
) -> Result<(String, Option<String>), TiebaError> {
    let cookies = parse_set_cookie_values(set_cookies);
    let bduss = find_cookie_value(&cookies, "BDUSS")
        .map(str::to_owned)
        .or_else(|| extract_quoted_value(text, "bduss"))
        .ok_or_else(|| TiebaError::Decode("qrbdusslogin 响应里没有 BDUSS".to_owned()))?;
    let stoken =
        extract_stoken(text).or_else(|| find_cookie_value(&cookies, "STOKEN").map(str::to_owned));
    Ok((bduss, stoken))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 只有一条 Set-Cookie 头的便捷构造。
    fn one(header: &str) -> Vec<String> {
        vec![header.to_owned()]
    }

    #[test]
    fn set_cookie取名字值并忽略属性() {
        let pairs = parse_set_cookie_values(&one(
            "BAIDUID=ABCDEF12:FG=1; expires=Thu, 01 Jan 2027 00:00:00 GMT; domain=.baidu.com; path=/",
        ));
        assert_eq!(
            pairs,
            vec![("BAIDUID".to_owned(), "ABCDEF12:FG=1".to_owned())]
        );
        // 多条头各取一个；无等号或空值跳过
        let pairs = parse_set_cookie_values(&[
            "H_PS_PSSID=12345_67890; path=/; domain=.baidu.com".to_owned(),
            "BIDUPSID=FAKE_SID".to_owned(),
            "invalid".to_owned(),
            "EMPTY=".to_owned(),
            String::new(),
        ]);
        assert_eq!(
            pairs,
            vec![
                ("H_PS_PSSID".to_owned(), "12345_67890".to_owned()),
                ("BIDUPSID".to_owned(), "FAKE_SID".to_owned()),
            ]
        );
    }

    #[test]
    fn getqrcode响应解析() {
        let text =
            r#"{"errno":0,"imgurl":"passport.baidu.com/cgi-bin/genimage?FAKE","sign":"FAKE_SIGN"}"#;
        let (imgurl, sign) = parse_qrcode_response(text).expect("应解析成功");
        assert_eq!(imgurl, "passport.baidu.com/cgi-bin/genimage?FAKE");
        assert_eq!(sign, "FAKE_SIGN");
        for bad in [
            r#"{"errno":1}"#,
            r#"{"imgurl":"","sign":"FAKE"}"#,
            r#"{"imgurl":"FAKE"}"#,
            "<html>风控页面</html>",
        ] {
            let err = parse_qrcode_response(bad).expect_err("应报错");
            assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
            // 错误信息不携带响应内容
            assert!(!err.to_string().contains("FAKE"), "实际 {err}");
        }
    }

    #[test]
    fn getapi单引号json解析token() {
        let text = "{'err_no':0,'data':{'token':'FAKE_TOKEN'}}";
        assert_eq!(
            parse_token_response(text).expect("应解析成功"),
            "FAKE_TOKEN"
        );
        for bad in ["<html>", "{'err_no':1}", "{'data':{}}"] {
            let err = parse_token_response(bad).expect_err("应报错");
            assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
            assert!(!err.to_string().contains("data"), "实际 {err}");
        }
    }

    #[test]
    fn jsonp解包与裸json() {
        let value = unwrap_jsonp(r#"tangram({"errno":0})"#).expect("JSONP 应解包");
        assert_eq!(value.get("errno").and_then(Value::as_i64), Some(0));
        let value = unwrap_jsonp(r#"{"errno":0}"#).expect("裸 JSON 应解析");
        assert_eq!(value.get("errno").and_then(Value::as_i64), Some(0));
        let err = unwrap_jsonp("<html>").expect_err("应报错");
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
    }

    /// unicast 的 JSONP 文本夹具（引号按真实响应转义）。
    fn unicast_text(channel_v_json: &str) -> String {
        let escaped = channel_v_json.replace('"', "\\\"");
        format!(r#"tangram({{"errno":0,"channel_v":"{escaped}"}})"#)
    }

    /// 判定 unicast 解析结果为等待扫码。
    fn is_waiting(text: &str) -> bool {
        matches!(parse_unicast(text), Ok(UnicastOutcome::Waiting))
    }

    #[test]
    fn unicast等待扫码() {
        // 没有 channel_v（无人扫码）与 status=0 且 v 为空都算等待
        assert!(is_waiting(&unicast_text("{}")));
        assert!(is_waiting(&unicast_text(r#"{"status":0,"v":""}"#)));
        assert!(is_waiting(r#"tangram({"errno":0})"#));
    }

    #[test]
    fn unicast已扫码待确认() {
        assert!(matches!(
            parse_unicast(&unicast_text(r#"{"status":1}"#)),
            Ok(UnicastOutcome::Scanned)
        ));
    }

    #[test]
    fn unicast已确认取一次性凭据() {
        assert!(matches!(
            parse_unicast(&unicast_text(r#"{"status":0,"v":"FAKE_ONESHOT"}"#)),
            Ok(UnicastOutcome::Confirmed(one_shot)) if one_shot == "FAKE_ONESHOT"
        ));
    }

    #[test]
    fn unicast失效() {
        // errno -1：channel 无效（sign 错误或二维码过期），服务端不挂连接直接返回
        let err_text = r#"tangram({"errno":-1,"err_msg":""})"#;
        assert!(matches!(
            parse_unicast(err_text),
            Ok(UnicastOutcome::Expired)
        ));
        // channel_v 内容不是 JSON：响应异常
        assert!(parse_unicast(r#"tangram({"errno":0,"channel_v":"<html>"})"#).is_err());
    }

    #[test]
    fn unicast_errno1是长轮询无事件_不算失效() {
        // 实测：长轮询窗口内无事件时服务端挂住约 30 秒后返回 errno 1，应继续等待
        assert!(matches!(
            parse_unicast(r#"tangram({"errno":1,"err_msg":""})"#),
            Ok(UnicastOutcome::Waiting)
        ));
    }

    /// qrbdusslogin 响应文本夹具（stokenList 的引号按参考实现注释转义为 \&quot;）。
    const LOGIN_TEXT: &str = r#"({"err_no":0,"displayName": "FAKE_USER","portraitUrl": "FAKE_PORTRAIT","bduss": "FAKE_BDUSS_FROM_BODY","stokenList":"[\&quot;tb#FAKE_STOKEN_TB\&quot;,\&quot;pp#FAKE_STOKEN_PP\&quot;]"})"#;

    #[test]
    fn 正文取bduss与贴吧域stoken() {
        assert_eq!(
            extract_quoted_value(LOGIN_TEXT, "bduss").as_deref(),
            Some("FAKE_BDUSS_FROM_BODY")
        );
        assert_eq!(
            extract_stoken(LOGIN_TEXT).as_deref(),
            Some("FAKE_STOKEN_TB")
        );
        // 只有非 tb 前缀条目时兜底取第一个带前缀的
        let text = r#"{"stokenList":"[\&quot;pp#FAKE_ONLY_PP\&quot;,\\&quot;x\\&quot;]"}"#;
        assert_eq!(extract_stoken(text).as_deref(), Some("FAKE_ONLY_PP"));
        // 没有 stokenList
        assert_eq!(extract_stoken(r#"{"bduss": "FAKE"}"#), None);
        // 残缺的字符串（没有结尾引号）
        assert_eq!(extract_stoken(r#"{"stokenList":"[\"tb#FAKE"#), None);
    }

    #[test]
    fn 登录响应_stoken优先文本_兜底cookie() {
        // 响应文本齐全：BDUSS 取文本（无 Set-Cookie），stoken 取 tb# 条目
        let (bduss, stoken) = parse_login_response(&[], LOGIN_TEXT).expect("应解析成功");
        assert_eq!(bduss, "FAKE_BDUSS_FROM_BODY");
        assert_eq!(stoken.as_deref(), Some("FAKE_STOKEN_TB"));

        // Set-Cookie 有 BDUSS 时优先用 Cookie 的；文本里没有 stokenList 时兜底 Cookie 的 STOKEN
        let cookies = one("BDUSS=FAKE_BDUSS_COOKIE; path=/; domain=.baidu.com");
        let (bduss, stoken) =
            parse_login_response(&cookies, r#"{"err_no":0}"#).expect("应解析成功");
        assert_eq!(bduss, "FAKE_BDUSS_COOKIE");
        assert_eq!(stoken.as_deref(), None);

        // 每条 Set-Cookie 头只有一个 Cookie：BDUSS 与 STOKEN 分两条
        let cookies = vec![
            "BDUSS=FAKE_BDUSS_COOKIE; path=/; domain=.baidu.com".to_owned(),
            "STOKEN=FAKE_STOKEN_COOKIE; path=/".to_owned(),
        ];
        let (_, stoken) = parse_login_response(&cookies, LOGIN_TEXT).expect("应解析成功");
        // 文本的 tb# 条目优先于 Cookie 里的 passport 域 STOKEN
        assert_eq!(stoken.as_deref(), Some("FAKE_STOKEN_TB"));
        let (_, stoken) = parse_login_response(&cookies, r#"{"err_no":0}"#).expect("应解析成功");
        assert_eq!(stoken.as_deref(), Some("FAKE_STOKEN_COOKIE"));
    }

    #[test]
    fn 登录响应_无bduss报错() {
        let err = parse_login_response(&[], r#"{"err_no":1}"#).expect_err("应报错");
        assert!(matches!(err, TiebaError::Decode(_)), "实际 {err}");
        assert!(!err.to_string().contains("FAKE"), "实际 {err}");
    }

    #[test]
    fn qrbdusslogin路径对一次性凭据percent编码() {
        let path = build_qrbdusslogin_path("FAKE_ONESHOT", 1700000000);
        assert!(path.starts_with("/v3/login/main/qrbdusslogin?v=1700000000&bduss=FAKE_ONESHOT&"));
        assert!(path.ends_with("&traceid="));
        // 特殊字符必须被编码，不破坏查询串结构
        let path = build_qrbdusslogin_path("a b&c=d", 1);
        assert!(path.contains("bduss=a+b%26c%3Dd"));
        assert_eq!(path.matches('&').count(), 6);
    }

    #[test]
    fn unicast路径对sign编码() {
        let path = build_unicast_path("FAKE_SIGN", 1700000000);
        assert!(path.starts_with("/channel/unicast?channel_id=FAKE_SIGN&tpl=mn&gid="));
        assert!(path.contains("callback=tangram_guid_1561776159383"));
        assert!(path.contains("tt=1700000000&_=1700000000"));
        let path = build_unicast_path("a b&c", 1);
        assert!(path.contains("channel_id=a+b%26c"));
    }

    #[test]
    fn getapi路径形态() {
        let path = build_getapi_path(1700000000);
        assert!(path.starts_with("/v2/api/?getapi&token=&tpl=tb"));
        assert!(path.contains("tt=1700000000"));
        assert!(path.contains("time=1700000000"));
        assert!(path.contains(&format!("gid={DEV_GID}")));
        assert!(path.ends_with("alg=v3"));
        assert!(!path.contains(' '));
    }

    #[test]
    fn 时间戳合理() {
        assert!(now_unix_secs().expect("应成功") > 1_700_000_000);
    }

    #[test]
    fn 状态枚举序列化形态() {
        assert_eq!(
            serde_json::to_string(&QrStatus::Waiting).expect("序列化"),
            "\"waiting\""
        );
        assert_eq!(
            serde_json::to_string(&QrStatus::Scanned).expect("序列化"),
            "\"scanned\""
        );
        assert_eq!(
            serde_json::to_string(&QrStatus::Confirmed).expect("序列化"),
            "\"confirmed\""
        );
        assert_eq!(
            serde_json::to_string(&QrStatus::Expired).expect("序列化"),
            "\"expired\""
        );
    }

    /// 轮询状态的 Debug 是脱敏实现：只显示长度，不出现内容。
    #[test]
    fn 轮询状态debug脱敏() {
        let state = QrPollState {
            sign: "FAKE_SIGN".to_owned(),
            token: "FAKE_TOKEN".to_owned(),
            cookie: vec![("BAIDUID".to_owned(), "FAKE_BAIDUID".to_owned())],
            one_shot: Some("FAKE_ONESHOT".to_owned()),
        };
        let text = format!("{state:?}");
        assert!(text.contains("sign_len: 9"), "实际 {text}");
        assert!(text.contains("one_shot_len: Some(12)"), "实际 {text}");
        assert!(!text.contains("FAKE"), "Debug 不应出现内容：{text}");
    }
}
