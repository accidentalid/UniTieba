//! 回复（楼层 / 楼中楼）：`/c/c/post/add?cmd=309731`，protobuf 通道。
//!
//! **楼层回复与楼中楼是同一个接口**，靠三个字段区分（照搬 Oolong
//! `app/.../data/post/PostRepository.kt::ReplyTarget.toRequest`，其测试文件明确了三种形态）：
//! - 回复主题（新增一层）：`post_from = "13"`，不带引用字段；
//! - 回复某楼层（引用该楼层新增一层）：`post_from = "0"`，`quote_id` 与 `repostid`
//!   都是被回复楼层的 pid，可选 `reply_uid`（被 @ 用户的 uid）；
//! - 楼中楼内回复：不带 `post_from`，`quote_id` / `repostid` 同上，
//!   另带 `sub_post_id`（被回复的子回复 pid）。
//!   TiebaDesktop `tieba_apis.py::add_post` 只覆盖第一种（`post_from = "3"`，
//!   不带任何引用字段），两种取值不一致，这里取 Oolong 的三分法。
//!
//! 请求字段的其余部分是两家参考客户端的并集：业务常量（`anonymous="1"`、
//! `vcode_tag="12"`、`new_vcode="1"` 等）取 Oolong / TiebaDesktop 都发送的值；
//! `from_fourm_id`、`with_tail` 取 TiebaDesktop。验证码答案经
//! [`CaptchaAnswer`] 回填 `vcode` / `vcode_md5` / `vcode_type`（对照 Oolong
//! `repository.reply` 的 `captcha == null ? it : it.copy(...)`）。
//!
//! 公共参数经 [`Session::common_req_with_stoken`]（BDUSS / STOKEN / tbs 只经 Session）；
//! Oolong 的 multipart 里还附带 message-task 表单字段（本项目 protobuf 通道只有
//! 单文件部件，且那些字段是任务系统的，不带也能发）。
//!
//! 响应解析对照 Oolong `PostRemoteDataSource.checkResponse`：
//! `info.need_vcode == "1"` 或错误码 5 / 6 → 返回[`PostOutcome::VerificationRequired`]
//! （验证参数先取 `info`（PostAntiInfo）再退回 `anti`（VcodeInfo））；
//! 227001 / 220009 / 3250017 / 3250020-3250024 同样归入需要验证；
//! 成功取 `data.tid` / `data.pid`（字符串形态的 i64，tid 取不到时回退入参），
//! `anti_stat.tbs` 非空时作为刷新后的 tbs 返回（Oolong 会话会立即换用）。

use prost::Message as _;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

use super::{
    CaptchaAnswer, PostOutcome, ReplyInput, ReplyTarget, extract_challenge, join_notices, parse_id,
    verification_outcome,
};

/// 接口路径。
const PATH: &str = "/c/c/post/add";
/// 命令号（Oolong `PostService.addPost`）。
const CMD: u32 = 309731;

/// 回复（楼层 / 楼中楼共用，需登录态；游客由服务端返回未登录错误）。
///
/// 首次调用 `captcha` 传 `None`；拿到 [`PostOutcome::VerificationRequired`] 后，
/// 用户完成验证，把 [`CaptchaChallenge`] 里的 `vcode_md5` / `vcode_type` 与用户答案
/// 组成 [`CaptchaAnswer`] 再调一次。
pub async fn add_post(
    client: &ApiClient,
    session: &Session,
    input: ReplyInput,
    captcha: Option<CaptchaAnswer>,
) -> Result<PostOutcome, TiebaError> {
    let request = build_add_post_request(session, &input, captcha.as_ref())?;
    let bytes = client.proto(CMD, PATH, request.encode_to_vec()).await?;
    let response = tb::AddPostResIdl::decode(bytes.as_ref())
        .map_err(|err| TiebaError::Decode(format!("AddPostResIdl 解码失败: {err}")))?;
    parse_post_response(response, input.thread_id)
}

/// 构造回复请求（纯函数）。校验入参：吧 id / 帖 id / 楼层 pid 为正数、
/// 吧名与正文非空、验证码答案三项齐全。公开给 `probe_posting` 做 dry-run
/// （同 `messages/notify.rs` 的 pub 解析函数先例）。
pub fn build_add_post_request(
    session: &Session,
    input: &ReplyInput,
    captcha: Option<&CaptchaAnswer>,
) -> Result<tb::AddPostReqIdl, TiebaError> {
    if input.forum_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "forum_id 必须为正数: {}",
            input.forum_id
        )));
    }
    if input.thread_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "thread_id 必须为正数: {}",
            input.thread_id
        )));
    }
    if input.forum_name.trim().is_empty() {
        return Err(TiebaError::InvalidInput("forum_name 不能为空".to_owned()));
    }
    if input.content.trim().is_empty() {
        return Err(TiebaError::InvalidInput("content 不能为空".to_owned()));
    }
    if let Some(answer) = captcha {
        validate_captcha_answer(answer)?;
    }

    let mut common = session.common_req_with_stoken(LATEST_VERSION);
    common.tbs = session.tbs.clone().unwrap_or_default();

    let mut data = tb::add_post_req_idl::DataReq {
        common: Some(common),
        // 业务常量字段（照搬参考客户端，非默认值的字符串字段在 proto3 里会真实上线）
        anonymous: "1".to_owned(),
        can_no_forum: "0".to_owned(),
        is_feedback: "0".to_owned(),
        takephoto_num: "0".to_owned(),
        entrance_type: "0".to_owned(),
        vcode_tag: "12".to_owned(),
        new_vcode: "1".to_owned(),
        is_ad: "0".to_owned(),
        is_addition: "0".to_owned(),
        is_barrage: "0".to_owned(),
        is_giftpost: "0".to_owned(),
        is_pictxt: "0".to_owned(),
        is_twzhibo_thread: "0".to_owned(),
        floor_num: "0".to_owned(),
        // 回复目标定位
        tid: input.thread_id.to_string(),
        fid: input.forum_id.to_string(),
        from_fourm_id: input.forum_id.to_string(),
        kw: input.forum_name.clone(),
        content: input.content.clone(),
        // 展示名取登录时保存的本人昵称（Oolong 的 posterName.nameShow()）
        name_show: session
            .user
            .as_ref()
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        // TiebaDesktop 回复固定带尾巴与分数占位
        with_tail: 1,
        ..tb::add_post_req_idl::DataReq::default()
    };
    apply_target(&mut data, input.target)?;
    if let Some(answer) = captcha {
        data.vcode = answer.vcode.clone();
        data.vcode_md5 = answer.vcode_md5.clone();
        data.vcode_type = answer.vcode_type.clone();
    }
    Ok(tb::AddPostReqIdl { data: Some(data) })
}

/// 按回复目标填引用字段（纯函数，三种形态见模块注释）。
fn apply_target(
    data: &mut tb::add_post_req_idl::DataReq,
    target: ReplyTarget,
) -> Result<(), TiebaError> {
    match target {
        ReplyTarget::Thread => {
            // 回复主题本身：Oolong 还带 barrage_time="0"
            data.post_from = "13".to_owned();
            data.barrage_time = "0".to_owned();
        }
        ReplyTarget::Floor {
            post_id,
            reply_user_id,
        } => {
            if post_id <= 0 {
                return Err(TiebaError::InvalidInput(format!(
                    "post_id 必须为正数: {post_id}"
                )));
            }
            if let Some(uid) = reply_user_id
                && uid <= 0
            {
                return Err(TiebaError::InvalidInput(format!(
                    "reply_user_id 必须为正数: {uid}"
                )));
            }
            data.post_from = "0".to_owned();
            let pid = post_id.to_string();
            data.quote_id = pid.clone();
            data.repostid = pid;
            if let Some(uid) = reply_user_id {
                data.reply_uid = uid.to_string();
            }
        }
        ReplyTarget::SubPost {
            post_id,
            sub_post_id,
            reply_user_id,
        } => {
            if post_id <= 0 {
                return Err(TiebaError::InvalidInput(format!(
                    "post_id 必须为正数: {post_id}"
                )));
            }
            if sub_post_id <= 0 {
                return Err(TiebaError::InvalidInput(format!(
                    "sub_post_id 必须为正数: {sub_post_id}"
                )));
            }
            if let Some(uid) = reply_user_id
                && uid <= 0
            {
                return Err(TiebaError::InvalidInput(format!(
                    "reply_user_id 必须为正数: {uid}"
                )));
            }
            // 楼中楼内回复不带 post_from（Oolong 的三分法）
            let pid = post_id.to_string();
            data.quote_id = pid.clone();
            data.repostid = pid;
            data.sub_post_id = sub_post_id.to_string();
            if let Some(uid) = reply_user_id {
                data.reply_uid = uid.to_string();
            }
        }
    }
    Ok(())
}

/// 校验验证码答案三项都非空（发新帖复用）。
pub(crate) fn validate_captcha_answer(answer: &CaptchaAnswer) -> Result<(), TiebaError> {
    if answer.vcode.trim().is_empty() {
        return Err(TiebaError::InvalidInput(
            "captcha.vcode 不能为空".to_owned(),
        ));
    }
    if answer.vcode_md5.trim().is_empty() {
        return Err(TiebaError::InvalidInput(
            "captcha.vcode_md5 不能为空".to_owned(),
        ));
    }
    if answer.vcode_type.trim().is_empty() {
        return Err(TiebaError::InvalidInput(
            "captcha.vcode_type 不能为空".to_owned(),
        ));
    }
    Ok(())
}

/// 解析回复响应（纯函数），`fallback_tid` 是入参的 thread_id（服务端回显的 tid
/// 取不到时使用，对照 Oolong `response.tid.toLongOrNull() ?: target.threadId`）。
pub(crate) fn parse_post_response(
    response: tb::AddPostResIdl,
    fallback_tid: i64,
) -> Result<PostOutcome, TiebaError> {
    let error = response.error.unwrap_or_default();
    let code = i64::from(error.errorno);
    let data = response.data;

    let need_vcode = data
        .as_ref()
        .and_then(|data| data.info.as_ref())
        .is_some_and(|info| info.need_vcode == "1");
    let challenge = extract_challenge(
        data.as_ref().and_then(|data| data.info.as_ref()),
        data.as_ref().and_then(|data| data.anti.as_ref()),
    );
    let fresh_tbs = data
        .as_ref()
        .and_then(|data| data.anti_stat.as_ref())
        .map(|anti| anti.tbs.clone())
        .filter(|tbs| !tbs.is_empty());

    if let Some(outcome) = verification_outcome(
        code,
        &error.errmsg,
        need_vcode,
        challenge,
        fresh_tbs.clone(),
    ) {
        return Ok(outcome);
    }
    if code != 0 {
        return Err(TiebaError::Api {
            code,
            message: error.errmsg,
        });
    }

    let data = data.ok_or_else(|| TiebaError::Decode("回复响应缺少 data".to_owned()))?;
    let post_id = parse_id(&data.pid, "pid")?;
    let thread_id = parse_id(&data.tid, "tid").unwrap_or(fallback_tid);
    Ok(PostOutcome::Posted {
        thread_id,
        post_id,
        notice: join_notices(&data.msg, &data.pre_msg, &data.ext_msg),
        fresh_tbs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                name: "测试昵称".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        }
    }

    fn thread_input() -> ReplyInput {
        ReplyInput {
            forum_id: 52,
            forum_name: "测试吧".to_owned(),
            thread_id: 9,
            target: ReplyTarget::Thread,
            content: "内容".to_owned(),
        }
    }

    fn build(input: &ReplyInput) -> tb::add_post_req_idl::DataReq {
        build_add_post_request(&logged_session(), input, None)
            .expect("request")
            .data
            .expect("data")
    }

    #[test]
    fn 回复主题的公共字段() {
        let data = build(&thread_input());
        let common = data.common.expect("common");
        // 凭据只经 Session 助手进入请求
        assert_eq!(common.bduss, "FAKE_BDUSS_FOR_TEST");
        assert_eq!(common.stoken, "FAKE_STOKEN_FOR_TEST");
        assert_eq!(common.tbs, "FAKE_TBS_FOR_TEST");
        assert_eq!(common.client_type, 2);
        // 业务常量（参考客户端固定值）
        assert_eq!(data.anonymous, "1");
        assert_eq!(data.vcode_tag, "12");
        assert_eq!(data.new_vcode, "1");
        assert_eq!(data.entrance_type, "0");
        assert_eq!(data.is_twzhibo_thread, "0");
        assert_eq!(data.with_tail, 1);
        // 定位与内容
        assert_eq!(data.tid, "9");
        assert_eq!(data.fid, "52");
        assert_eq!(data.from_fourm_id, "52");
        assert_eq!(data.kw, "测试吧");
        assert_eq!(data.content, "内容");
        assert_eq!(data.name_show, "测试昵称");
        assert!(data.vcode.is_empty());
    }

    #[test]
    fn 三种回复目标的区分字段() {
        // 主题：post_from="13" + barrage_time="0"，无引用字段
        let data = build(&thread_input());
        assert_eq!(data.post_from, "13");
        assert_eq!(data.barrage_time, "0");
        assert!(data.quote_id.is_empty());
        assert!(data.repostid.is_empty());
        assert!(data.sub_post_id.is_empty());
        assert!(data.reply_uid.is_empty());

        // 楼层：post_from="0"，quote_id / repostid = 楼层 pid，可选 reply_uid
        let mut input = thread_input();
        input.target = ReplyTarget::Floor {
            post_id: 50,
            reply_user_id: Some(7),
        };
        let data = build(&input);
        assert_eq!(data.post_from, "0");
        assert!(data.barrage_time.is_empty());
        assert_eq!(data.quote_id, "50");
        assert_eq!(data.repostid, "50");
        assert_eq!(data.reply_uid, "7");
        assert!(data.sub_post_id.is_empty());

        // 楼中楼：不带 post_from，多 sub_post_id
        input.target = ReplyTarget::SubPost {
            post_id: 50,
            sub_post_id: 60,
            reply_user_id: None,
        };
        let data = build(&input);
        assert!(data.post_from.is_empty());
        assert_eq!(data.quote_id, "50");
        assert_eq!(data.repostid, "50");
        assert_eq!(data.sub_post_id, "60");
        assert!(data.reply_uid.is_empty());
    }

    #[test]
    fn 带验证码答案重发() {
        let answer = CaptchaAnswer {
            vcode: "{\"pass\":true}".to_owned(),
            vcode_md5: "md5".to_owned(),
            vcode_type: "6".to_owned(),
        };
        let data = build_add_post_request(&logged_session(), &thread_input(), Some(&answer))
            .expect("request")
            .data
            .expect("data");
        assert_eq!(data.vcode, "{\"pass\":true}");
        assert_eq!(data.vcode_md5, "md5");
        assert_eq!(data.vcode_type, "6");
        // 游客也能构造（bduss 为空串）
        let data = build_add_post_request(&Session::default(), &thread_input(), None)
            .expect("request")
            .data
            .expect("data");
        assert!(data.common.expect("common").bduss.is_empty());
    }

    #[test]
    fn 回复入参校验() {
        let session = logged_session();
        let mut input = thread_input();
        input.forum_id = 0;
        assert!(matches!(
            build_add_post_request(&session, &input, None),
            Err(TiebaError::InvalidInput(_))
        ));
        let mut input = thread_input();
        input.thread_id = -1;
        assert!(matches!(
            build_add_post_request(&session, &input, None),
            Err(TiebaError::InvalidInput(_))
        ));
        for bad_kw in ["", "   "] {
            let mut input = thread_input();
            input.forum_name = bad_kw.to_owned();
            assert!(matches!(
                build_add_post_request(&session, &input, None),
                Err(TiebaError::InvalidInput(_))
            ));
        }
        for bad_content in ["", "  "] {
            let mut input = thread_input();
            input.content = bad_content.to_owned();
            assert!(matches!(
                build_add_post_request(&session, &input, None),
                Err(TiebaError::InvalidInput(_))
            ));
        }
        // 楼层 / 楼中楼的 pid 必须为正数
        for target in [
            ReplyTarget::Floor {
                post_id: 0,
                reply_user_id: None,
            },
            ReplyTarget::SubPost {
                post_id: 1,
                sub_post_id: 0,
                reply_user_id: None,
            },
            ReplyTarget::Floor {
                post_id: 1,
                reply_user_id: Some(0),
            },
        ] {
            let mut input = thread_input();
            input.target = target;
            assert!(
                matches!(
                    build_add_post_request(&session, &input, None),
                    Err(TiebaError::InvalidInput(_))
                ),
                "{target:?} 应被拒绝"
            );
        }
        // 验证码答案三项必须齐全
        for answer in [
            CaptchaAnswer {
                vcode: String::new(),
                vcode_md5: "m".to_owned(),
                vcode_type: "6".to_owned(),
            },
            CaptchaAnswer {
                vcode: "v".to_owned(),
                vcode_md5: String::new(),
                vcode_type: "6".to_owned(),
            },
            CaptchaAnswer {
                vcode: "v".to_owned(),
                vcode_md5: "m".to_owned(),
                vcode_type: String::new(),
            },
        ] {
            assert!(matches!(
                build_add_post_request(&session, &thread_input(), Some(&answer)),
                Err(TiebaError::InvalidInput(_))
            ));
        }
    }

    fn response_with(data: tb::add_post_res_idl::DataRes) -> tb::AddPostResIdl {
        tb::AddPostResIdl {
            error: Some(tb::Error::default()),
            data: Some(data),
        }
    }

    #[test]
    fn 解析成功响应() {
        let response = response_with(tb::add_post_res_idl::DataRes {
            tid: "9".to_owned(),
            pid: "100".to_owned(),
            msg: "发送成功".to_owned(),
            ..tb::add_post_res_idl::DataRes::default()
        });
        let outcome = parse_post_response(response, 9).expect("outcome");
        assert_eq!(
            outcome,
            PostOutcome::Posted {
                thread_id: 9,
                post_id: 100,
                notice: "发送成功".to_owned(),
                fresh_tbs: None,
            }
        );
    }

    #[test]
    fn 成功且带刷新的tbs() {
        let response = response_with(tb::add_post_res_idl::DataRes {
            pid: "100".to_owned(),
            anti_stat: Some(tb::Anti {
                tbs: "NEW_TBS".to_owned(),
                ..tb::Anti::default()
            }),
            ..tb::add_post_res_idl::DataRes::default()
        });
        let outcome = parse_post_response(response, 9).expect("outcome");
        let PostOutcome::Posted {
            thread_id,
            fresh_tbs,
            ..
        } = outcome
        else {
            panic!("应为 Posted");
        };
        // tid 缺失（空串）时回退入参的 thread_id
        assert_eq!(thread_id, 9);
        assert_eq!(fresh_tbs.as_deref(), Some("NEW_TBS"));
    }

    #[test]
    fn 需要验证码不是普通失败() {
        // need_vcode="1" + 验证码字段在 info 里
        let response = tb::AddPostResIdl {
            error: Some(tb::Error {
                errorno: 0,
                errmsg: String::new(),
            }),
            data: Some(tb::add_post_res_idl::DataRes {
                info: Some(tb::PostAntiInfo {
                    need_vcode: "1".to_owned(),
                    vcode_md5: "md5".to_owned(),
                    vcode_type: "6".to_owned(),
                    vcode_pic_url: "https://pic".to_owned(),
                    vcode_extra: None,
                }),
                ..tb::add_post_res_idl::DataRes::default()
            }),
        };
        let outcome = parse_post_response(response, 9).expect("outcome");
        let PostOutcome::VerificationRequired {
            code,
            verification,
            captcha,
            ..
        } = outcome
        else {
            panic!("应为 VerificationRequired");
        };
        assert_eq!(code, 0);
        assert_eq!(verification, super::super::VerificationKind::Captcha);
        let captcha = captcha.expect("有验证参数");
        assert_eq!(captcha.vcode_md5, "md5");
        assert_eq!(captcha.pic_url, "https://pic");

        // 错误码 5（无 info）时验证字段退回 anti（VcodeInfo）
        let response = tb::AddPostResIdl {
            error: Some(tb::Error {
                errorno: 5,
                errmsg: "请输入验证码".to_owned(),
            }),
            data: Some(tb::add_post_res_idl::DataRes {
                anti: Some(tb::VcodeInfo {
                    vcode_md5: "md5-anti".to_owned(),
                    vcode_type: "4".to_owned(),
                    ..tb::VcodeInfo::default()
                }),
                ..tb::add_post_res_idl::DataRes::default()
            }),
        };
        let outcome = parse_post_response(response, 9).expect("outcome");
        let PostOutcome::VerificationRequired { code, captcha, .. } = outcome else {
            panic!("应为 VerificationRequired");
        };
        assert_eq!(code, 5);
        assert_eq!(captcha.expect("有验证参数").vcode_md5, "md5-anti");
    }

    #[test]
    fn 普通业务错误照常抛出() {
        let response = tb::AddPostResIdl {
            error: Some(tb::Error {
                errorno: 4,
                errmsg: "吧不存在".to_owned(),
            }),
            data: None,
        };
        let err = parse_post_response(response, 9).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 4, .. }));
        assert!(err.to_string().contains("吧不存在"));
    }

    #[test]
    fn 认不出的响应形态() {
        // 成功但没有 data
        let response = tb::AddPostResIdl {
            error: Some(tb::Error::default()),
            data: None,
        };
        assert!(matches!(
            parse_post_response(response, 9),
            Err(TiebaError::Decode(_))
        ));
        // data 里没有 pid
        let response = response_with(tb::add_post_res_idl::DataRes::default());
        assert!(matches!(
            parse_post_response(response, 9),
            Err(TiebaError::Decode(_))
        ));
        // 解不出 protobuf 字节
        let garbage = [0xffu8, 0xff, 0xff, 0x01];
        assert!(tb::AddPostResIdl::decode(garbage.as_slice()).is_err());
    }
}
