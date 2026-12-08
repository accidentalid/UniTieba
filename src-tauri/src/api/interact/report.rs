//! 举报入口（`c/f/ueg/checkjubao`，App 表单通道）。
//!
//! 只移植请求构造与错误解析（对照 Oolong `ThreadRemoteDataSource::reportUrl`）：
//! 表单 `category="1"` + `pid`，凭据随表单；响应为顶层 `errno` / `errmsg`
//! 加 `data.url`——服务端为这次举报准备的网页地址，由客户端打开。
//! 举报行为的提交在该网页上完成，本模块不代提交。

use serde_json::Value;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

use super::{ReportInfo, check_top_errno, send_app_signed};

/// 接口路径。
const PATH: &str = "/c/f/ueg/checkjubao";

/// 举报类别（Oolong 固定传 "1"）。
const CATEGORY: &str = "1";

/// 获取举报帖子的入口页地址（需登录态）。`pid` 为要举报的楼层 / 楼中楼 pid。
pub async fn get_report_url(
    client: &ApiClient,
    session: &Session,
    pid: i64,
) -> Result<ReportInfo, TiebaError> {
    let form = build_report_form(session, pid)?;
    let value = send_app_signed(client, PATH, &form).await?;
    check_top_errno(&value)?;
    parse_report_info(&value)
}

/// 构造举报表单（纯函数）：凭据 + category + pid。
pub(crate) fn build_report_form(
    session: &Session,
    pid: i64,
) -> Result<Vec<(String, String)>, TiebaError> {
    if pid <= 0 {
        return Err(TiebaError::InvalidInput(format!("pid 必须为正数: {pid}")));
    }
    let mut form = session.cred_form();
    form.push(("category".to_owned(), CATEGORY.to_owned()));
    form.push(("pid".to_owned(), pid.to_string()));
    Ok(form)
}

/// 解析举报响应（纯函数）：`data.url` 缺失视为响应异常（这个地址就是本接口的产出）。
pub(crate) fn parse_report_info(value: &Value) -> Result<ReportInfo, TiebaError> {
    let url = value
        .pointer("/data/url")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if url.is_empty() {
        return Err(TiebaError::Decode("举报响应缺少 data.url".to_owned()));
    }
    Ok(ReportInfo {
        url: url.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    #[test]
    fn 举报表单字段() {
        let session = Session {
            creds: Some(fake_creds()),
            ..Session::default()
        };
        let form = build_report_form(&session, 800).expect("form");
        let pairs: Vec<(&str, &str)> = form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert!(pairs.contains(&("BDUSS", "FAKE_BDUSS_FOR_TEST")));
        assert!(pairs.contains(&("stoken", "FAKE_STOKEN_FOR_TEST")));
        assert!(pairs.contains(&("category", "1")));
        assert!(pairs.contains(&("pid", "800")));
    }

    #[test]
    fn 非法pid被拒绝() {
        let session = Session::default();
        assert!(matches!(
            build_report_form(&session, 0),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            build_report_form(&session, -3),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 解析举报地址() {
        let value =
            json!({"errno": 0, "errmsg": "", "data": {"url": "https://tieba.baidu.com/report"}});
        let info = parse_report_info(&value).unwrap();
        assert_eq!(info.url, "https://tieba.baidu.com/report");
        // 缺 url 是响应异常
        assert!(matches!(
            parse_report_info(&json!({"errno": 0})),
            Err(TiebaError::Decode(_))
        ));
        // errno 非 0 由 check_top_errno 处理
        let err = check_top_errno(&json!({"errno": 404, "errmsg": "帖子不存在"})).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 404, .. }));
    }
}
