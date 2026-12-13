//! 首页「热门」信息流接口（cmd=309661，protobuf 通道）。
//!
//! 请求字段与解析对照 Oolong `explore/ExploreService.kt`、
//! `explore/ExploreRemoteDataSource.kt` 的 `hotThreads()`（GPL-3.0）。
//!
//! 热门流是单页接口：按频道（tabCode，`all` 为全部频道）一次返回热帖与热门话题，
//! 协议里没有翻页参数，解析结果的 has_more 恒为 false。

use prost::Message;
use serde::Serialize;

use super::{FeedPagination, FeedThread, feed_thread_from_pb, is_promotion};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// 热门流的频道分类（来自 `hot_thread_tab_info`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HotTab {
    /// 频道代码（传回 `get_hot_threads` 的 `tabCode`，如 `"all"`、`"game"`）。
    pub code: String,
    /// 频道展示名（如 `"全部"`、`"游戏"`）。
    pub name: String,
}

/// 首页「热门」流的一页：热帖列表 + 服务端下发的频道分类。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HotFeedPage {
    pub page: FeedPagination,
    pub items: Vec<FeedThread>,
    pub tabs: Vec<HotTab>,
}

/// `get_hot_threads` 的命令号。
const CMD: u32 = 309661;

/// 接口路径。
const PATH: &str = "/c/f/forum/hotThreadList";

/// 全部频道的 tabCode。
pub const TAB_ALL: &str = "all";

/// 构造热门流请求（纯函数）。`tab_code` 如 `all`，或某个频道的代码。
fn build_request(
    session: &Session,
    tab_code: &str,
) -> Result<tb::HotThreadListRequest, TiebaError> {
    if tab_code.is_empty() {
        return Err(TiebaError::InvalidInput(
            "tab_code 不能为空（全部频道用 \"all\"）".to_owned(),
        ));
    }
    Ok(tb::HotThreadListRequest {
        data: Some(tb::HotThreadListRequestData {
            common: Some(session.common_req(LATEST_VERSION)),
            tab_code: tab_code.to_owned(),
            // Oolong 固定传 "1"
            tab_id: "1".to_owned(),
        }),
    })
}

/// 把响应归一化为热门流页（纯函数）。
fn parse_feed_page(res: tb::HotThreadListResponse) -> Result<HotFeedPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("HotThreadListResponse 缺少 data".to_owned()))?;
    let items = data
        .thread_info
        .iter()
        .filter(|thread| !is_promotion(thread))
        .map(feed_thread_from_pb)
        .collect();
    let tabs: Vec<_> = data
        .hot_thread_tab_info
        .into_iter()
        .filter(|t| !t.tab_code.trim().is_empty() && !t.tab_name.trim().is_empty())
        .map(|t| HotTab {
            code: t.tab_code,
            name: t.tab_name,
        })
        .collect();
    // 单页接口，没有下一页
    Ok(HotFeedPage {
        page: FeedPagination {
            has_more: false,
            page_tag: String::new(),
            request_unix: 0,
        },
        items,
        tabs,
    })
}

/// 拉取首页「热门」信息流。
///
/// `tab_code` 传 [`TAB_ALL`]（全部）或具体频道代码；游客可读。
pub async fn get_hot_threads(
    client: &ApiClient,
    session: &Session,
    tab_code: &str,
) -> Result<HotFeedPage, TiebaError> {
    let req = build_request(session, tab_code)?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::HotThreadListResponse::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("HotThreadListResponse: {err}")))?;
    parse_feed_page(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;

    fn guest() -> Session {
        Session::default()
    }

    fn data(req: &tb::HotThreadListRequest) -> &tb::HotThreadListRequestData {
        req.data.as_ref().expect("应有 data")
    }

    #[test]
    fn 请求字段与协议一致() {
        let req = build_request(&guest(), TAB_ALL).unwrap();
        let d = data(&req);
        assert_eq!(d.tab_code, "all");
        assert_eq!(d.tab_id, "1");
        assert_eq!(
            d.common.as_ref().expect("应有 common").client_version,
            LATEST_VERSION
        );
        assert_eq!(
            d.common.as_ref().expect("应有 common").client_type,
            CLIENT_TYPE_ANDROID
        );
        assert!(build_request(&guest(), "").is_err());
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::HotThreadListResponse {
            error: Some(tb::Error {
                errorno: 5,
                errmsg: "频道不存在".to_owned(),
            }),
            data: None,
        };
        assert!(matches!(parse_feed_page(res), Err(TiebaError::Api { .. })));
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_feed_page(tb::HotThreadListResponse {
                error: None,
                data: None
            }),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 热帖归一为卡片且单页无下一页() {
        let res = tb::HotThreadListResponse {
            error: None,
            data: Some(tb::HotThreadListResponseData {
                thread_info: vec![
                    tb::ThreadInfo {
                        id: 910_003,
                        title: "热门帖".to_owned(),
                        reply_num: 88,
                        ..tb::ThreadInfo::default()
                    },
                    tb::ThreadInfo {
                        id: 910_007,
                        is_ad: 1,
                        ..tb::ThreadInfo::default()
                    },
                ],
                topic_list: Vec::new(),
                hot_thread_tab_info: vec![
                    tb::FrsTabInfo {
                        tab_id: 1,
                        tab_name: "全部".to_owned(),
                        tab_code: "all".to_owned(),
                    },
                    tb::FrsTabInfo {
                        tab_id: 2,
                        tab_name: "游戏".to_owned(),
                        tab_code: "game".to_owned(),
                    },
                    tb::FrsTabInfo {
                        tab_id: 3,
                        tab_name: String::new(),
                        tab_code: "empty".to_owned(),
                    },
                ],
            }),
        };
        let page = parse_feed_page(res).unwrap();
        assert!(!page.page.has_more);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].id, 910_003);
        assert_eq!(page.items[0].reply_num, 88);
        assert_eq!(
            page.tabs,
            vec![
                HotTab {
                    code: "all".to_owned(),
                    name: "全部".to_owned(),
                },
                HotTab {
                    code: "game".to_owned(),
                    name: "游戏".to_owned(),
                },
            ]
        );
    }
}
