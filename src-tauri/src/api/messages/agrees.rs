//! 收到的赞（`c/u/feed/agreeme`，protobuf 通道，cmd=309593）。
//!
//! 移植自 Oolong（GPL-3.0）`core/network/src/main/java/oolong/core/network/message/`
//! 下的 `MessageRemoteDataSource.agreeMe` 与 `MessageService.MessageProtoService`，
//! proto 结构来自 `proto/AgreeMe/AgreeMeRequest.proto` / `AgreeMeResponse.proto`。
//! 条目语义对照 aiotieba `api/get_agrees` 的 `Agree`（The Unlicense）与 Oolong 的
//! proto 注释：一条记录是「某人赞了用户的某个楼层（type=1）、楼中楼回复（type=2）
//! 或主题帖首楼（type=3）」。注意「@ 我的」的 `type` 取值含义与此不同。
//!
//! 游标翻页：`last_agree_id` 为上一页最后一条记录的 id，0 表示取最新一页；
//! 该接口只能按 agree_id 向前翻页，不支持页码。

use prost::Message;
use serde::Serialize;

use super::{MessageQuotePost, MessageThreadRef, UserBrief};
use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_agrees` 的命令号。
const CMD: u32 = 309593;
/// `get_agrees` 的接口路径。
const PATH: &str = "/c/u/feed/agreeme";

/// Oolong 固定的单页条数。
pub const DEFAULT_PAGE_SIZE: u32 = 20;

/// 一条收到的赞。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgreeItem {
    /// 点赞记录 id（向前翻页的游标）。
    pub id: i64,
    /// 点赞的人。
    pub user: UserBrief,
    /// 被赞内容所在的主题帖（吧、帖子、标题）。
    pub thread: MessageThreadRef,
    /// 被赞的楼层 / 楼中楼（点赞对象是主题帖首楼时为 null）。
    pub post: Option<MessageQuotePost>,
    /// 被赞对象类型：1 主题帖里的楼层 / 2 楼中楼回复 / 3 主题帖（首楼）；未知为 0
    /// （Oolong：1 a post in the thread, 2 a reply inside a post；aiotieba：1 POST / 2 COMMENT / 3 THREAD）。
    pub kind: i32,
    /// 点赞时间（Unix 秒）。
    pub create_time: i64,
    /// 被赞内容是否已被删除。
    pub is_del: bool,
    /// 跳转 scheme（服务端给的落地页地址，可能为空）。
    pub target_scheme: String,
}

/// 收到的赞页。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgreesPage {
    /// 是否还有更早的记录（只能向前翻页）。
    pub has_more: bool,
    /// 本页条目（按时间从新到旧）。
    pub items: Vec<AgreeItem>,
}

/// 拉取收到的赞（需登录态）。
///
/// `last_agree_id` 为上一页最后一条记录的 id（0 取最新一页）；`rn` 为单页条数
/// （Oolong 固定 [`DEFAULT_PAGE_SIZE`]）。该接口只能按 agree_id 向前翻页。
pub async fn get_agrees(
    client: &ApiClient,
    session: &Session,
    last_agree_id: i64,
    rn: u32,
) -> Result<AgreesPage, TiebaError> {
    let req = build_request(
        session.common_req_with_stoken(LATEST_VERSION),
        last_agree_id,
        rn,
    );
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::AgreeMeResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("AgreeMeResIdl: {err}")))?;
    parse_agrees(res)
}

/// 构造收到的赞请求（纯函数）。公共参数由调用方传入（有 STOKEN 则带，见
/// `Session::common_req_with_stoken`）。
///
/// Oolong 还带设备屏幕参数 scr_w / scr_h / scr_dip（字段 4-6）；本项目没有
/// 设备指纹模块，保留字段号但不赋值（proto3 默认 0）。
fn build_request(common: tb::CommonReq, last_agree_id: i64, rn: u32) -> tb::AgreeMeReqIdl {
    tb::AgreeMeReqIdl {
        data: Some(tb::agree_me_req_idl::DataReq {
            common: Some(common),
            id: last_agree_id.max(0) as u64,
            // rn 是 i32 字段：超范围时截到上限，不回绕成负数
            rn: rn.min(i32::MAX as u32) as i32,
            ..tb::agree_me_req_idl::DataReq::default()
        }),
    }
}

/// 解析收到的赞响应（纯函数）。
fn parse_agrees(res: tb::AgreeMeResIdl) -> Result<AgreesPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("AgreeMeResIdl 缺少 data".to_owned()))?;

    let items = data
        .agree_list
        .iter()
        .map(|item| {
            let thread = item.thread_info.as_ref();
            let post = item.post_info.as_ref().map(|post| MessageQuotePost {
                post_id: post.id,
                text: post.content.iter().map(|frag| frag.text.as_str()).collect(),
                // 被赞的是本人自己的楼层，接口的楼层信息里没有作者资料
                user: None,
            });
            let agreeer = item.agreeer.as_ref();
            AgreeItem {
                id: item.id as i64,
                user: UserBrief {
                    id: agreeer.map_or(0, |user| user.id),
                    name: agreeer.map_or_else(String::new, |user| user.name.clone()),
                    nick_name: agreeer.map_or_else(String::new, |user| user.name_show.clone()),
                    portrait: agreeer
                        .map_or_else(String::new, |user| super::trim_portrait(&user.portrait)),
                },
                thread: MessageThreadRef {
                    forum_id: thread.map_or(0, |thread| thread.fid),
                    forum_name: thread.map_or_else(String::new, |thread| thread.fname.clone()),
                    thread_id: thread.map_or(0, |thread| thread.id),
                    title: thread.map_or_else(String::new, |thread| thread.title.clone()),
                },
                post,
                kind: item.r#type,
                create_time: i64::from(item.time),
                is_del: item.is_del != 0,
                target_scheme: item.target_scheme.clone(),
            }
        })
        .collect();
    Ok(AgreesPage {
        has_more: data.has_more != 0,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(id: i64) -> tb::ThreadInfo {
        tb::ThreadInfo {
            id,
            fid: 3056531,
            fname: "csgo".to_owned(),
            title: "原帖标题".to_owned(),
            ..tb::ThreadInfo::default()
        }
    }

    fn agreeer() -> tb::User {
        tb::User {
            id: 42,
            name: "旧名".to_owned(),
            name_show: "昵称".to_owned(),
            portrait: "tb.1.42/xx?settled=xxxx".to_owned(),
            ..tb::User::default()
        }
    }

    #[test]
    fn 请求字段与参考库一致() {
        let session = Session::default();
        let req = build_request(session.common_req_with_stoken(LATEST_VERSION), 12345, 20);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.id, 12345);
        assert_eq!(d.rn, 20);
        let common = d.common.as_ref().unwrap();
        assert_eq!(common.client_version, LATEST_VERSION);
        // 游客不带 BDUSS / stoken
        assert!(common.bduss.is_empty());
        assert!(common.stoken.is_empty());
        // Oolong 的设备屏幕参数本项目不赋值
        assert_eq!(d.scr_w, 0);
        // 游标与条数越界时不回绕
        let req = build_request(tb::CommonReq::default(), -5, u32::MAX);
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.id, 0);
        assert_eq!(d.rn, i32::MAX);
    }

    #[test]
    fn 解析点赞列表() {
        let res = tb::AgreeMeResIdl {
            error: None,
            data: Some(tb::agree_me_res_idl::DataRes {
                has_more: 1,
                agree_list: vec![tb::agree_me_res_idl::data_res::AgreeItem {
                    thread_info: Some(thread(100)),
                    time: 1_700_000_000,
                    is_del: 0,
                    // 1 = 主题帖里的楼层
                    r#type: 1,
                    id: 9_876,
                    agreeer: Some(agreeer()),
                    post_info: Some(tb::Post {
                        id: 200,
                        content: vec![tb::PbContent {
                            text: "被赞的楼层".to_owned(),
                            ..tb::PbContent::default()
                        }],
                        ..tb::Post::default()
                    }),
                    target_scheme: "tb://thread?tid=100".to_owned(),
                }],
            }),
        };
        let page = parse_agrees(res).unwrap();
        assert!(page.has_more);
        assert_eq!(page.items.len(), 1);
        let item = &page.items[0];
        assert_eq!(item.id, 9_876);
        assert_eq!(item.user.id, 42);
        assert_eq!(item.user.nick_name, "昵称");
        // portrait 的 ? 附加段被截掉
        assert_eq!(item.user.portrait, "tb.1.42/xx");
        assert_eq!(item.thread.thread_id, 100);
        assert_eq!(item.thread.forum_name, "csgo");
        assert_eq!(item.thread.title, "原帖标题");
        let post = item.post.as_ref().unwrap();
        assert_eq!(post.post_id, 200);
        assert_eq!(post.text, "被赞的楼层");
        assert_eq!(item.kind, 1);
        assert_eq!(item.create_time, 1_700_000_000);
        assert!(!item.is_del);
    }

    #[test]
    fn 点赞对象是主题帖时没有楼层() {
        let res = tb::AgreeMeResIdl {
            error: None,
            data: Some(tb::agree_me_res_idl::DataRes {
                has_more: 0,
                agree_list: vec![tb::agree_me_res_idl::data_res::AgreeItem {
                    thread_info: Some(thread(100)),
                    // 3 = 主题帖（首楼）
                    r#type: 3,
                    id: 1,
                    ..tb::agree_me_res_idl::data_res::AgreeItem::default()
                }],
            }),
        };
        let page = parse_agrees(res).unwrap();
        assert!(!page.has_more);
        assert!(page.items[0].post.is_none());
        assert_eq!(page.items[0].kind, 3);
    }

    #[test]
    fn 业务错误透传() {
        let res = tb::AgreeMeResIdl {
            error: Some(tb::Error {
                errorno: 400001,
                errmsg: "未登录".to_owned(),
            }),
            data: None,
        };
        match parse_agrees(res) {
            Err(TiebaError::Api {
                code: 400001,
                message,
            }) => assert_eq!(message, "未登录"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 缺数据时报错() {
        let res = tb::AgreeMeResIdl::default();
        assert!(matches!(parse_agrees(res), Err(TiebaError::Decode(_))));
    }
}
