//! 查贴吧 id（fid）：web 通道 `/f/commit/share/fnameShareApi`，游客可用的公开接口。
//!
//! 请求与解析对照 aiotieba `api/get_fid`（The Unlicense）：
//! 无签名 GET，业务错误码在 `no` / `error` 字段（发送侧已由 [`crate::http::check_json_error`] 统一检查）。

use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;

/// 接口路径。
const PATH: &str = "/f/commit/share/fnameShareApi";

/// 通过吧名查询 fid（游客公开接口，不携带任何凭据）。
///
/// 返回值即吧 id；吧不存在时服务端会以业务错误码或 fid=0 表示。
pub async fn get_fid(client: &ApiClient, fname: &str) -> Result<i64, TiebaError> {
    check_fname(fname)?;
    let params = [
        ("fname".to_owned(), fname.to_owned()),
        ("ie".to_owned(), "utf-8".to_owned()),
    ];
    let value = client.web_get(PATH, &params, None).await?;
    parse_fid(&value)
}

/// 吧名非空校验（可离线单测）。
fn check_fname(fname: &str) -> Result<(), TiebaError> {
    if fname.is_empty() {
        return Err(TiebaError::InvalidInput("吧名不能为空".to_owned()));
    }
    Ok(())
}

/// 从 JSON 响应里解析 fid（纯函数）。
///
/// `data.fid` 可能为数字或数字字符串；为 0 表示吧不存在（对照 aiotieba 的
/// `TiebaValueError("fid is 0")`），归为响应异常。
fn parse_fid(value: &Value) -> Result<i64, TiebaError> {
    let raw = value
        .pointer("/data/fid")
        .ok_or_else(|| TiebaError::Decode("响应缺少 data.fid".to_owned()))?;
    let fid = raw
        .as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
        .ok_or_else(|| TiebaError::Decode(format!("data.fid 无法识别: {raw}")))?;
    if fid == 0 {
        return Err(TiebaError::Decode(
            "data.fid 为 0（吧可能不存在）".to_owned(),
        ));
    }
    Ok(fid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 数字型fid解析() {
        let value = json!({"no": 0, "error": "", "data": {"fid": 3056531, "fname": "csgo"}});
        assert_eq!(parse_fid(&value).unwrap(), 3056531);
    }

    #[test]
    fn 字符串型fid解析() {
        let value = json!({"data": {"fid": "12345"}});
        assert_eq!(parse_fid(&value).unwrap(), 12345);
    }

    #[test]
    fn 缺少data_fid是响应异常() {
        assert!(matches!(
            parse_fid(&json!({"no": 0, "data": {}})),
            Err(TiebaError::Decode(_))
        ));
        assert!(matches!(parse_fid(&json!({})), Err(TiebaError::Decode(_))));
    }

    #[test]
    fn fid为0是响应异常() {
        let value = json!({"data": {"fid": 0}});
        assert!(matches!(parse_fid(&value), Err(TiebaError::Decode(_))));
    }

    #[test]
    fn 无法识别的fid() {
        let value = json!({"data": {"fid": true}});
        assert!(matches!(parse_fid(&value), Err(TiebaError::Decode(_))));
    }

    #[test]
    fn 空吧名被拒绝() {
        assert!(matches!(check_fname(""), Err(TiebaError::InvalidInput(_))));
        assert!(check_fname("csgo").is_ok());
    }
}
