//! 首页「推荐」信息流接口（cmd=309264，protobuf 通道）。
//!
//! 请求字段与解析对照 Oolong `explore/ExploreService.kt`、
//! `explore/ExploreRemoteDataSource.kt` 的 `personalized()`（GPL-3.0）。
//!
//! 推荐流没有传统分页：接口不返回 has_more 等分页字段，Oolong 用跨调用递增的
//! `request_times` 让服务端续流。本实现无状态，以页码充作 `request_times`；
//! 返回空列表时视为没有下一页。推荐流通常需要登录态，游客态只保证返回正常错误。

use prost::Message;

use super::{FeedPage, FeedPagination, feed_thread_from_pb};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_personalized` 的命令号。
const CMD: u32 = 309264;

/// 接口路径。
const PATH: &str = "/c/f/excellent/personalized";

/// 构造推荐流请求（纯函数）。
///
/// `page` 从 1 起；`refresh` 为用户下拉刷新（load_type=1，条数交给服务端），
/// 否则为滚到底部追加（load_type=2，每页 12 帖、前置 11 帖广告位）。
fn build_request(
    session: &Session,
    page: u32,
    refresh: bool,
) -> Result<tb::PersonalizedRequest, TiebaError> {
    if page < 1 || page > i32::MAX as u32 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }
    Ok(tb::PersonalizedRequest {
        data: Some(tb::PersonalizedRequestData {
            // 位置信息对照 Oolong CommonParams.appPos()：不定位、已连 Wi-Fi、BD09 坐标系
            app_pos: Some(tb::AppPosInfo {
                ap_connected: true,
                coordinate_type: "BD09LL".to_owned(),
                ..tb::AppPosInfo::default()
            }),
            common: Some(session.common_req(LATEST_VERSION)),
            load_type: if refresh { 1 } else { 2 },
            pn: page,
            need_tags: 0,
            page_thread_count: u32::from(!refresh) * 12,
            pre_ad_thread_count: i32::from(!refresh) * 11,
            sug_count: 0,
            tag_code: 0,
            q_type: 2,
            need_forumlist: 0,
            new_net_type: 1,
            new_install: 0,
            // Oolong 里是跨调用递增的计数器；无状态实现以页码充作续流计数
            request_times: page as i32,
            invoke_source: String::new(),
            // 桌面端没有移动设备屏幕信息，先传 0，服务端若挑剔再调整
            scr_dip: 0.0,
            scr_h: 0,
            scr_w: 0,
            is_newfeed: 1,
            is_new_user: 0,
            cache_column_style: 1,
            ..tb::PersonalizedRequestData::default()
        }),
    })
}

/// 把响应归一化为信息流页（纯函数）。
fn parse_feed_page(res: tb::PersonalizedResponse) -> Result<FeedPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("PersonalizedResponse 缺少 data".to_owned()))?;
    let items: Vec<_> = data.thread_list.iter().map(feed_thread_from_pb).collect();
    // 接口不返回分页字段：本页还有货就当还有下一页
    let has_more = !items.is_empty();
    Ok(FeedPage {
        page: FeedPagination {
            has_more,
            page_tag: String::new(),
            request_unix: 0,
        },
        items,
    })
}

/// 拉取一页首页「推荐」信息流。
///
/// `page` 从 1 起（pn 原样传给服务端）；`refresh` 为下拉刷新。
pub async fn get_personalized(
    client: &ApiClient,
    session: &Session,
    page: u32,
    refresh: bool,
) -> Result<FeedPage, TiebaError> {
    let req = build_request(session, page, refresh)?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::PersonalizedResponse::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("PersonalizedResponse: {err}")))?;
    parse_feed_page(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;

    fn guest() -> Session {
        Session::default()
    }

    fn data(req: &tb::PersonalizedRequest) -> &tb::PersonalizedRequestData {
        req.data.as_ref().expect("应有 data")
    }

    fn common(req: &tb::PersonalizedRequest) -> &tb::CommonReq {
        data(req).common.as_ref().expect("应有 common")
    }

    #[test]
    fn 追加页请求字段与协议一致() {
        let req = build_request(&guest(), 2, false).unwrap();
        let d = data(&req);
        assert_eq!(d.pn, 2);
        assert_eq!(d.load_type, 2);
        assert_eq!(d.page_thread_count, 12);
        assert_eq!(d.pre_ad_thread_count, 11);
        assert_eq!(d.request_times, 2);
        assert_eq!(d.q_type, 2);
        assert_eq!(d.new_net_type, 1);
        assert_eq!(d.is_newfeed, 1);
        assert_eq!(d.cache_column_style, 1);
        assert!(d.app_pos.as_ref().expect("应有 app_pos").ap_connected);
        assert_eq!(common(&req).client_version, LATEST_VERSION);
        assert_eq!(common(&req).client_type, CLIENT_TYPE_ANDROID);
        assert!(common(&req).bduss.is_empty());
    }

    #[test]
    fn 刷新页条数交给服务端() {
        let req = build_request(&guest(), 1, true).unwrap();
        let d = data(&req);
        assert_eq!(d.load_type, 1);
        assert_eq!(d.page_thread_count, 0);
        assert_eq!(d.pre_ad_thread_count, 0);
    }

    #[test]
    fn 页码越界被拒绝() {
        for bad_page in [0, u32::MAX] {
            assert!(matches!(
                build_request(&guest(), bad_page, false),
                Err(TiebaError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::PersonalizedResponse {
            error: Some(tb::Error {
                errorno: 300001,
                errmsg: "需要登录".to_owned(),
            }),
            data: None,
        };
        match parse_feed_page(res) {
            Err(TiebaError::Api {
                code: 300001,
                message,
            }) => assert_eq!(message, "需要登录"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_feed_page(tb::PersonalizedResponse {
                error: None,
                data: None
            }),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 帖子列表归一为卡片且空页没有下一页() {
        let res = tb::PersonalizedResponse {
            error: None,
            data: Some(tb::PersonalizedResponseData {
                thread_list: vec![tb::ThreadInfo {
                    id: 910_002,
                    title: "推荐帖".to_owned(),
                    ..tb::ThreadInfo::default()
                }],
                thread_personalized: Vec::new(),
            }),
        };
        let page = parse_feed_page(res).unwrap();
        assert!(page.page.has_more);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].id, 910_002);
        assert_eq!(page.items[0].title, "推荐帖");

        let empty = parse_feed_page(tb::PersonalizedResponse {
            error: None,
            data: Some(tb::PersonalizedResponseData::default()),
        })
        .unwrap();
        assert!(!empty.page.has_more);
        assert!(empty.items.is_empty());
    }
}
