//! 热门话题榜接口（cmd=309289，protobuf 通道）。
//!
//! 请求字段与解析对照 Oolong `explore/ExploreService.kt`、
//! `explore/ExploreRemoteDataSource.kt` 的 `topics()`（GPL-3.0）。

use prost::Message;
use serde::Serialize;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_topic_list` 的命令号。
const CMD: u32 = 309289;

/// 接口路径。
const PATH: &str = "/c/f/recommend/topicList";

/// 热门话题。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TopicItem {
    /// 话题 id。
    pub topic_id: i64,
    /// 话题名。
    pub topic_name: String,
    /// 讨论数。
    pub discuss_num: i64,
    /// 标记（1 新话题，2 热门；对照 Oolong 的 topicTag）。
    pub tag: i32,
    /// 话题简介。
    pub topic_desc: String,
    /// 话题封面图 URL。
    pub topic_pic: String,
}

/// 构造话题榜请求（纯函数）。
fn build_request(session: &Session) -> tb::TopicListRequest {
    tb::TopicListRequest {
        data: Some(tb::TopicListRequestData {
            common: Some(session.common_req(LATEST_VERSION)),
            // 参数取值照搬 Oolong topics()
            call_from: "newbang".to_owned(),
            list_type: "all".to_owned(),
            need_tab_list: "0".to_owned(),
            fid: 0,
        }),
    }
}

/// 把响应归一化为话题列表（纯函数）：优先旧版 topic_bang 榜单，为空时用新版 topic_list。
fn parse_topics(res: tb::TopicListResponse) -> Result<Vec<TopicItem>, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("TopicListResponse 缺少 data".to_owned()))?;

    let from_list = |list: &[tb::TopicList]| {
        list.iter()
            .map(|topic| TopicItem {
                topic_id: topic.topic_id as i64,
                topic_name: topic.topic_name.clone(),
                discuss_num: topic.discuss_num as i64,
                tag: topic.tag,
                topic_desc: topic.topic_desc.clone(),
                topic_pic: topic.topic_pic.clone(),
            })
            .collect::<Vec<_>>()
    };
    let mut topics = data
        .topic_bang
        .as_ref()
        .map_or_else(Vec::new, |bang| from_list(&bang.topic_list));
    if topics.is_empty() {
        topics = data
            .topic_list
            .iter()
            .map(|topic| TopicItem {
                topic_id: topic.topic_id,
                topic_name: topic.topic_name.clone(),
                discuss_num: topic.discuss_num,
                tag: topic.topic_tag,
                topic_desc: topic.topic_desc.clone(),
                topic_pic: topic.topic_image.clone(),
            })
            .collect();
    }
    Ok(topics)
}

/// 拉取热门话题榜。
pub async fn get_topic_list(
    client: &ApiClient,
    session: &Session,
) -> Result<Vec<TopicItem>, TiebaError> {
    let req = build_request(session);
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::TopicListResponse::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("TopicListResponse: {err}")))?;
    parse_topics(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guest() -> Session {
        Session::default()
    }

    #[test]
    fn 请求参数照搬oolong() {
        let req = build_request(&guest());
        let d = req.data.as_ref().expect("应有 data");
        assert_eq!(d.call_from, "newbang");
        assert_eq!(d.list_type, "all");
        assert_eq!(d.need_tab_list, "0");
        assert_eq!(d.fid, 0);
        assert_eq!(
            d.common.as_ref().expect("应有 common").client_version,
            LATEST_VERSION
        );
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::TopicListResponse {
            error: Some(tb::Error {
                errorno: 6,
                errmsg: "服务错误".to_owned(),
            }),
            data: None,
        };
        assert!(matches!(parse_topics(res), Err(TiebaError::Api { .. })));
    }

    #[test]
    fn 优先旧版榜单为空时用新版() {
        let res = tb::TopicListResponse {
            error: None,
            data: Some(tb::TopicListResponseData {
                topic_bang: Some(tb::TopicListModule {
                    topic_list: vec![tb::TopicList {
                        topic_id: 810_001,
                        topic_name: "旧版话题".to_owned(),
                        discuss_num: 120,
                        tag: 2,
                        topic_desc: "描述".to_owned(),
                        topic_pic: "pic.jpg".to_owned(),
                        ..tb::TopicList::default()
                    }],
                    ..tb::TopicListModule::default()
                }),
                ..tb::TopicListResponseData::default()
            }),
        };
        let topics = parse_topics(res).unwrap();
        assert_eq!(topics.len(), 1);
        assert_eq!(topics[0].topic_id, 810_001);
        assert_eq!(topics[0].topic_name, "旧版话题");
        assert_eq!(topics[0].tag, 2);

        let new_res = tb::TopicListResponse {
            error: None,
            data: Some(tb::TopicListResponseData {
                topic_list: vec![tb::NewTopicList {
                    topic_id: 810_002,
                    topic_name: "新版话题".to_owned(),
                    topic_desc: "新描述".to_owned(),
                    discuss_num: 66,
                    topic_image: "newpic.jpg".to_owned(),
                    topic_tag: 1,
                }],
                ..tb::TopicListResponseData::default()
            }),
        };
        let topics = parse_topics(new_res).unwrap();
        assert_eq!(topics.len(), 1);
        assert_eq!(topics[0].topic_id, 810_002);
        assert_eq!(topics[0].topic_pic, "newpic.jpg");
        assert_eq!(topics[0].tag, 1);
    }
}
