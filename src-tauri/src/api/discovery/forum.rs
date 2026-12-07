//! 吧详情：protobuf 通道 `getforumdetail`（cmd=303021，游客可用）。
//!
//! 请求与解析对照 aiotieba `api/get_forum_detail`（The Unlicense）。
//! 入参为吧名时先走 [`super::fid::get_fid`] 换成 fid（与 aiotieba client 的
//! `get_forum_detail(fname_or_fid)` 行为一致）。

use prost::Message;
use serde::{Deserialize, Serialize};

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// 命令号。
const CMD: u32 = 303021;

/// 接口路径。
const PATH: &str = "/c/f/forum/getforumdetail";

/// 吧的引用方式：按吧名或按 fid。
///
/// 传给前端时序列化为 `{"type": "name", "name": "..."}` 或 `{"type": "fid", "fid": 123}`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum ForumRef {
    /// 按吧名。
    Name(String),
    /// 按 fid。
    Fid(i64),
}

impl ForumRef {
    /// 从字符串构造：可解析成正整数时按 fid，否则按吧名。
    pub fn parse(raw: &str) -> Self {
        match raw.parse::<i64>() {
            Ok(fid) if fid > 0 => ForumRef::Fid(fid),
            _ => ForumRef::Name(raw.to_owned()),
        }
    }
}

/// 吧详情（吧页头部用）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumDetail {
    /// 吧 id（fid）。
    pub fid: i64,
    /// 吧名。
    pub fname: String,
    /// 一级分类（lv1_name，可能为空）。
    pub category: String,
    /// 吧头像（小图）。
    pub avatar: String,
    /// 吧头像（原图）。
    pub origin_avatar: String,
    /// 吧标语。
    pub slogan: String,
    /// 关注数（会员数）。
    pub member_num: i32,
    /// 发帖数（主题帖数）。
    pub post_num: i32,
    /// 是否已有吧主（对照 aiotieba：`new_strategy_text == "已有吧主"`）。
    pub has_bawu: bool,
}

/// 拉取吧详情（游客可用）。
///
/// `fname_or_fid` 按名时先查 fid；按 fid 时直接请求。
pub async fn get_forum_detail(
    client: &ApiClient,
    session: &Session,
    fname_or_fid: ForumRef,
) -> Result<ForumDetail, TiebaError> {
    let fid = match fname_or_fid {
        ForumRef::Fid(fid) => fid,
        ForumRef::Name(name) => super::fid::get_fid(client, &name).await?,
    };
    let req = build_request(session, fid)?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::GetForumDetailResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("GetForumDetailResIdl: {err}")))?;
    parse_forum_detail(res)
}

/// 构造请求消息（纯函数）：公共参数用最新版本号，其余只带 forum_id。
fn build_request(session: &Session, fid: i64) -> Result<tb::GetForumDetailReqIdl, TiebaError> {
    if fid <= 0 {
        return Err(TiebaError::InvalidInput(format!("fid 必须为正数: {fid}")));
    }
    Ok(tb::GetForumDetailReqIdl {
        data: Some(tb::get_forum_detail_req_idl::DataReq {
            forum_id: fid,
            common: Some(session.common_req(LATEST_VERSION)),
        }),
    })
}

/// 解析响应（纯函数）。
fn parse_forum_detail(res: tb::GetForumDetailResIdl) -> Result<ForumDetail, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("GetForumDetailResIdl 缺少 data".to_owned()))?;
    let forum = data.forum_info.ok_or_else(|| {
        TiebaError::Decode("GetForumDetailResIdl 缺少 data.forum_info".to_owned())
    })?;

    Ok(ForumDetail {
        fid: forum.forum_id as i64,
        fname: forum.forum_name,
        category: forum.lv1_name,
        avatar: forum.avatar,
        origin_avatar: forum.avatar_origin,
        slogan: forum.slogan,
        member_num: forum.member_count as i32,
        post_num: forum.thread_count as i32,
        has_bawu: data
            .election_tab
            .map(|tab| tab.new_strategy_text == "已有吧主")
            .unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;

    fn guest() -> Session {
        Session::default()
    }

    #[test]
    fn forumref解析() {
        assert_eq!(ForumRef::parse("3056531"), ForumRef::Fid(3056531));
        assert_eq!(ForumRef::parse("csgo"), ForumRef::Name("csgo".to_owned()));
        // 负数不是合法 fid 形态，按名处理（后续参数检查会拒绝）
        assert!(matches!(ForumRef::parse("-1"), ForumRef::Name(_)));
    }

    #[test]
    fn 请求字段与参考库一致() {
        let req = build_request(&guest(), 3056531).unwrap();
        let d = req.data.as_ref().unwrap();
        assert_eq!(d.forum_id, 3056531);
        let common = d.common.as_ref().unwrap();
        assert_eq!(common.client_version, LATEST_VERSION);
        assert!(common.bduss.is_empty());
        let logged = Session {
            creds: Some(fake_creds()),
            ..Session::default()
        };
        assert_eq!(
            build_request(&logged, 1)
                .unwrap()
                .data
                .as_ref()
                .unwrap()
                .common
                .as_ref()
                .unwrap()
                .bduss,
            "FAKE_BDUSS_FOR_TEST"
        );
    }

    #[test]
    fn fid非法被拒绝() {
        for bad in [0, -1] {
            assert!(matches!(
                build_request(&guest(), bad),
                Err(TiebaError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn 解析吧详情() {
        let res = tb::GetForumDetailResIdl {
            error: None,
            data: Some(tb::get_forum_detail_res_idl::DataRes {
                forum_info: Some(tb::get_forum_detail_res_idl::data_res::RecommendForumInfo {
                    forum_id: 3056531,
                    forum_name: "csgo".to_owned(),
                    avatar: "https://imgsrc.baidu.com/forum/small.jpg".to_owned(),
                    avatar_origin: "https://imgsrc.baidu.com/forum/origin.jpg".to_owned(),
                    slogan: "标语".to_owned(),
                    lv1_name: "游戏".to_owned(),
                    member_count: 1_234_567,
                    thread_count: 8_910,
                }),
                election_tab: Some(tb::get_forum_detail_res_idl::data_res::ManagerElectionTab {
                    new_strategy_text: "已有吧主".to_owned(),
                }),
            }),
        };
        let detail = parse_forum_detail(res).unwrap();
        assert_eq!(detail.fid, 3056531);
        assert_eq!(detail.fname, "csgo");
        assert_eq!(detail.category, "游戏");
        assert_eq!(detail.member_num, 1_234_567);
        assert_eq!(detail.post_num, 8_910);
        assert!(detail.has_bawu);
    }

    #[test]
    fn 无吧务信息时has_bawu为false() {
        let res = tb::GetForumDetailResIdl {
            error: None,
            data: Some(tb::get_forum_detail_res_idl::DataRes {
                forum_info: Some(Default::default()),
                election_tab: None,
            }),
        };
        let detail = parse_forum_detail(res).unwrap();
        assert!(!detail.has_bawu);
    }

    #[test]
    fn 吧详情业务错误与缺data() {
        let res = tb::GetForumDetailResIdl {
            error: Some(tb::Error {
                errorno: 4,
                errmsg: "吧不存在".to_owned(),
            }),
            data: None,
        };
        assert!(matches!(
            parse_forum_detail(res),
            Err(TiebaError::Api { code: 4, .. })
        ));
        let res = tb::GetForumDetailResIdl {
            error: None,
            data: None,
        };
        assert!(matches!(
            parse_forum_detail(res),
            Err(TiebaError::Decode(_))
        ));
    }
}
