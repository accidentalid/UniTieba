//! 推送通知与标记已读：WebSocket 协议的编解码纯函数。
//!
//! 移植自 aiotieba（The Unlicense）`api/push_notify`（cmd=202006，解析服务端
//! 经 WS 主动推送的 `PushNotifyResIdl`）与 `api/set_msg_readed`（cmd=205006，
//! `CommitReceivedPmsg`，把一条私信标记为已读）。两者在参考库里都走
//! WebSocket 通道（`ws_core.send` / 服务端推送），本项目尚无 WS 基础设施，
//! 因此这里只提供编解码纯函数，不做网络调用；接入 WS 后即可直接使用。
//! 代码里不打印任何请求 / 响应内容。

use prost::Message;
use serde::Serialize;

use crate::error::TiebaError;
use crate::proto::tb;

/// 推送通知的命令号（aiotieba `push_notify`）。
pub const PUSH_NOTIFY_CMD: u32 = 202006;
/// 标记已读的命令号（aiotieba `set_msg_readed`）。
pub const SET_MSG_READED_CMD: u32 = 205006;
/// 「已读」消息类型（aiotieba `MsgType.READED`）。
pub const MSG_TYPE_READED: i32 = 22;

/// 一条服务端主动推送的消息提醒。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PushNotify {
    /// 提醒类别（对应消息中心的各页签）。
    pub note_type: i32,
    /// 消息组 id。
    pub group_id: i64,
    /// 消息组类别。
    pub group_type: i32,
    /// 消息 id。
    pub msg_id: i64,
    /// 推送时间（Unix 秒；字段 `et` 为空时为 0）。
    pub create_time: i64,
}

/// 标记已读的结果。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetMsgReadedResult {
    /// 已读到的消息 id。
    pub read_msg_id: i64,
    /// 消息组 id。
    pub group_id: i64,
    /// 对方用户 id。
    pub to_uid: i64,
    /// 对方用户类型（0 表示普通用户）。
    pub to_user_type: i32,
}

/// 解析服务端推送的通知（纯函数）：`PushNotifyResIdl.multiMsg` 逐条摊平。
pub fn parse_push_notify(bytes: &[u8]) -> Result<Vec<PushNotify>, TiebaError> {
    let res = tb::PushNotifyResIdl::decode(bytes)
        .map_err(|err| TiebaError::Decode(format!("PushNotifyResIdl: {err}")))?;
    let notifies = res
        .multi_msg
        .iter()
        .map(|pusher| {
            let data = pusher.data.as_ref();
            // et 为推送时间字符串，空或非数字按 0 处理（aiotieba 同义）
            let et = data.map_or_else(String::new, |data| data.et.clone());
            PushNotify {
                note_type: data.map_or(0, |data| data.r#type),
                group_id: data.map_or(0, |data| data.group_id),
                group_type: data.map_or(0, |data| data.group_type),
                msg_id: data.map_or(0, |data| data.msg_id),
                create_time: et.trim().parse().unwrap_or(0),
            }
        })
        .collect();
    Ok(notifies)
}

/// 构造标记已读请求（纯函数），对照 aiotieba `set_msg_readed::pack_proto`。
///
/// `user_id` 为对方用户 id，`group_id` 为消息组 id，`msg_id` 为要标记的消息 id。
pub fn pack_set_msg_readed(user_id: i64, group_id: i64, msg_id: i64) -> Vec<u8> {
    tb::CommitReceivedPmsgReqIdl {
        data: Some(tb::commit_received_pmsg_req_idl::DataReq {
            group_id,
            to_uid: user_id,
            msg_type: MSG_TYPE_READED,
            msg_id,
        }),
    }
    .encode_to_vec()
}

/// 解析标记已读的响应（纯函数）。
pub fn parse_set_msg_readed(bytes: &[u8]) -> Result<SetMsgReadedResult, TiebaError> {
    let res = tb::CommitReceivedPmsgResIdl::decode(bytes)
        .map_err(|err| TiebaError::Decode(format!("CommitReceivedPmsgResIdl: {err}")))?;
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("CommitReceivedPmsgResIdl 缺少 data".to_owned()))?;
    Ok(SetMsgReadedResult {
        read_msg_id: data.read_msg_id,
        group_id: data.group_id,
        to_uid: data.to_uid,
        to_user_type: data.to_user_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_msg(
        group_id: i64,
        msg_id: i64,
        note_type: i32,
        group_type: i32,
        et: &str,
    ) -> tb::PushNotifyResIdl {
        tb::PushNotifyResIdl {
            multi_msg: vec![tb::push_notify_res_idl::PusherMsg {
                data: Some(tb::push_notify_res_idl::pusher_msg::PusherMsgInfo {
                    group_id,
                    msg_id,
                    r#type: note_type,
                    et: et.to_owned(),
                    group_type,
                }),
            }],
        }
    }

    #[test]
    fn 解析推送通知() {
        let mut res = push_msg(123, 456, 1, 2, "1700000000");
        res.multi_msg
            .push(tb::push_notify_res_idl::PusherMsg::default());
        let notifies = parse_push_notify(&res.encode_to_vec()).unwrap();
        assert_eq!(notifies.len(), 2);
        let first = &notifies[0];
        assert_eq!(first.note_type, 1);
        assert_eq!(first.group_id, 123);
        assert_eq!(first.group_type, 2);
        assert_eq!(first.msg_id, 456);
        assert_eq!(first.create_time, 1_700_000_000);
        // data 缺失时各字段为默认值
        assert_eq!(notifies[1], PushNotify::default());
    }

    #[test]
    fn et非法或为空时时间为零() {
        let res = push_msg(1, 2, 0, 0, "");
        let notifies = parse_push_notify(&res.encode_to_vec()).unwrap();
        assert_eq!(notifies[0].create_time, 0);
        let res = push_msg(1, 2, 0, 0, "not-a-number");
        let notifies = parse_push_notify(&res.encode_to_vec()).unwrap();
        assert_eq!(notifies[0].create_time, 0);
    }

    #[test]
    fn 推送响应非法时报错() {
        let err = parse_push_notify(&[0xff, 0xff]);
        assert!(matches!(err, Err(TiebaError::Decode(_))));
    }

    #[test]
    fn 标记已读请求字段与aiotieba一致() {
        let bytes = pack_set_msg_readed(42, 7, 9);
        let req = tb::CommitReceivedPmsgReqIdl::decode(&bytes[..]).unwrap();
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.to_uid, 42);
        assert_eq!(d.group_id, 7);
        assert_eq!(d.msg_id, 9);
        // MsgType.READED = 22
        assert_eq!(d.msg_type, MSG_TYPE_READED);
        assert_eq!(MSG_TYPE_READED, 22);
    }

    #[test]
    fn 解析标记已读响应() {
        let res = tb::CommitReceivedPmsgResIdl {
            error: None,
            data: Some(tb::commit_received_pmsg_res_idl::DataRes {
                read_msg_id: 9,
                group_id: 7,
                to_uid: 42,
                to_user_type: 0,
            }),
        };
        let result = parse_set_msg_readed(&res.encode_to_vec()).unwrap();
        assert_eq!(result.read_msg_id, 9);
        assert_eq!(result.group_id, 7);
        assert_eq!(result.to_uid, 42);
        assert_eq!(result.to_user_type, 0);
    }

    #[test]
    fn 标记已读业务错误() {
        let res = tb::CommitReceivedPmsgResIdl {
            error: Some(tb::Error {
                errorno: 5,
                errmsg: "操作失败".to_owned(),
            }),
            data: None,
        };
        match parse_set_msg_readed(&res.encode_to_vec()) {
            Err(TiebaError::Api { code: 5, message }) => assert_eq!(message, "操作失败"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 标记已读缺数据时报错() {
        let res = tb::CommitReceivedPmsgResIdl::default();
        assert!(matches!(
            parse_set_msg_readed(&res.encode_to_vec()),
            Err(TiebaError::Decode(_))
        ));
    }
}
