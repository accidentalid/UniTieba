//! 发新帖（发布主题）：`/c/c/thread/add?cmd=309730`，protobuf 通道。
//!
//! 请求字段照搬 TiebaDesktop `src/publics/baidu_features/tieba_apis.py::add_thread`：
//! 业务常量（`anonymous="1"`、`entrance_type="1"`、`call_from="2"`、`vcode_tag="12"`、
//! `new_vcode="1"` 等）、无标题模式（`is_ntitle="1"` 当且仅当标题为空）、吧内分区
//! （`tab_name` / `tab_id` / `is_general_tab="1"`）、求助贴（`is_question=1`），
//! 以及 `ext` 附加信息 JSON（`need_image`：正文含 `#(pic,` 片段时为 1；`is_hide`：
//! 主页隐藏；`content_statement`：内容声明；`need_follow_forum` 恒 0）。
//! 验证码答案回填 `vcode` / `vcode_md5` / `vcode_type`（`vcode_type == "6"` 时
//! `vcode` 传验证回调的 JSON 串，其余传文本，由调用方决定，本层原样透传）。
//!
//! 与参考库的差异：TiebaDesktop 在 `common` 里填了整套设备指纹（z_id / cuid /
//! sample_id / android_id 等），本项目按约定不仿造设备指纹，公共参数只经
//! [`Session::common_req_with_stoken`]（BDUSS / STOKEN / tbs）；
//! `name_show` 用登录时保存的昵称（参考库用 `get_self_info().show_name`，同义）。
//!
//! 响应与回复接口同构（`AddThreadResIdl`），解析同 [`super::reply::parse_post_response`]：
//! 成功取新 tid 与首楼 pid；验证码 / 安全验证归入
//! [`PostOutcome::VerificationRequired`]；`anti_stat.tbs` 刷新值一并返回。

use prost::Message as _;

use crate::consts::LATEST_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

use super::{
    CaptchaAnswer, NewThreadInput, PostOutcome, ThreadTab, extract_challenge, join_notices,
    parse_id, verification_outcome,
};

/// 接口路径。
const PATH: &str = "/c/c/thread/add";
/// 命令号（TiebaDesktop `add_thread` 的 cmd_id）。
const CMD: u32 = 309730;

/// 发新帖（需登录态；游客由服务端返回未登录错误）。
///
/// 首次调用 `captcha` 传 `None`；拿到 [`PostOutcome::VerificationRequired`] 后带
/// [`CaptchaAnswer`] 重发。标题与正文至少要有其一（参考库允许无标题，但正文为空的
/// 主题帖没有意义）。
pub async fn create_thread(
    client: &ApiClient,
    session: &Session,
    input: NewThreadInput,
    captcha: Option<CaptchaAnswer>,
) -> Result<PostOutcome, TiebaError> {
    let request = build_add_thread_request(session, &input, captcha.as_ref())?;
    let bytes = client.proto(CMD, PATH, request.encode_to_vec()).await?;
    let response = tb::AddThreadResIdl::decode(bytes.as_ref())
        .map_err(|err| TiebaError::Decode(format!("AddThreadResIdl 解码失败: {err}")))?;
    parse_thread_response(response)
}

/// 构造发新帖请求（纯函数）。校验：吧 id 为正数、吧名非空、标题与正文不同时为空、
/// 分区带名称与正数 id、验证码答案三项齐全。公开给 `probe_posting` 做 dry-run。
pub fn build_add_thread_request(
    session: &Session,
    input: &NewThreadInput,
    captcha: Option<&CaptchaAnswer>,
) -> Result<tb::AddThreadReqIdl, TiebaError> {
    if input.forum_id <= 0 {
        return Err(TiebaError::InvalidInput(format!(
            "forum_id 必须为正数: {}",
            input.forum_id
        )));
    }
    if input.forum_name.trim().is_empty() {
        return Err(TiebaError::InvalidInput("forum_name 不能为空".to_owned()));
    }
    if input.title.trim().is_empty() && input.content.trim().is_empty() {
        return Err(TiebaError::InvalidInput(
            "标题与正文不能同时为空".to_owned(),
        ));
    }
    if let Some(ThreadTab { tab_name, tab_id }) = &input.tab {
        if tab_name.trim().is_empty() {
            return Err(TiebaError::InvalidInput("tab.tab_name 不能为空".to_owned()));
        }
        if *tab_id <= 0 {
            return Err(TiebaError::InvalidInput(format!(
                "tab.tab_id 必须为正数: {tab_id}"
            )));
        }
    }
    if let Some(answer) = captcha {
        super::reply::validate_captcha_answer(answer)?;
    }

    let mut common = session.common_req_with_stoken(LATEST_VERSION);
    common.tbs = session.tbs.clone().unwrap_or_default();

    let no_title = input.title.trim().is_empty();
    let mut data = tb::add_thread_req_idl::DataReq {
        common: Some(common),
        // 业务常量字段（TiebaDesktop add_thread 固定值；proto3 零值字段不占字节，
        // 参考库里赋 "0" 的字段按缺省省略）
        anonymous: "1".to_owned(),
        can_no_forum: "0".to_owned(),
        is_feedback: "0".to_owned(),
        takephoto_num: "0".to_owned(),
        entrance_type: "1".to_owned(),
        vcode_tag: "12".to_owned(),
        new_vcode: "1".to_owned(),
        call_from: "2".to_owned(),
        is_forum_business_account: "0".to_owned(),
        is_pictxt: "0".to_owned(),
        is_hide: i32::from(input.hide_in_homepage).to_string(),
        is_question: i32::from(input.is_question),
        // 无标题模式：标题为空时 "1"（参考库 `is_ntitle = "1" if not title else "0"`）
        is_ntitle: if no_title { "1" } else { "0" }.to_owned(),
        // 定位与内容
        fid: input.forum_id.to_string(),
        kw: input.forum_name.clone(),
        title: input.title.clone(),
        content: input.content.clone(),
        name_show: session
            .user
            .as_ref()
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        ext: build_ext(input),
        ..tb::add_thread_req_idl::DataReq::default()
    };
    if let Some(ThreadTab { tab_name, tab_id }) = &input.tab {
        data.tab_name = tab_name.clone();
        data.tab_id = tab_id.to_string();
        data.is_general_tab = "1".to_owned();
    }
    if let Some(answer) = captcha {
        data.vcode = answer.vcode.clone();
        data.vcode_md5 = answer.vcode_md5.clone();
        data.vcode_type = answer.vcode_type.clone();
    }
    Ok(tb::AddThreadReqIdl { data: Some(data) })
}

/// 构造 `ext` 附加信息 JSON（纯函数），对照 TiebaDesktop 的 ext_json：
/// `need_image`（正文含图片片段）、`is_hide`（主页隐藏）、`need_follow_forum` 恒 0，
/// 有内容声明时附加 `content_statement`。紧凑序列化（无空格），键序与参考库
/// 不完全一致（服务端按 JSON 解析，键序无关）。
fn build_ext(input: &NewThreadInput) -> String {
    let mut ext = serde_json::Map::new();
    ext.insert(
        "need_image".to_owned(),
        serde_json::Value::from(i32::from(input.content.contains("#(pic,"))),
    );
    ext.insert(
        "is_hide".to_owned(),
        serde_json::Value::from(i32::from(input.hide_in_homepage)),
    );
    ext.insert("need_follow_forum".to_owned(), serde_json::Value::from(0));
    if !input.content_statement.trim().is_empty() {
        ext.insert(
            "content_statement".to_owned(),
            serde_json::Value::from(input.content_statement.clone()),
        );
    }
    serde_json::Value::Object(ext).to_string()
}

/// 解析发新帖响应（纯函数），与回复响应同构。
pub(crate) fn parse_thread_response(
    response: tb::AddThreadResIdl,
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

    let data = data.ok_or_else(|| TiebaError::Decode("发新帖响应缺少 data".to_owned()))?;
    let thread_id = parse_id(&data.tid, "tid")?;
    let post_id = parse_id(&data.pid, "pid").unwrap_or(0);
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

    fn input() -> NewThreadInput {
        NewThreadInput {
            forum_id: 52,
            forum_name: "测试吧".to_owned(),
            title: "标题".to_owned(),
            content: "正文".to_owned(),
            is_question: false,
            hide_in_homepage: false,
            content_statement: String::new(),
            tab: None,
        }
    }

    fn build(session: &Session, input: &NewThreadInput) -> tb::add_thread_req_idl::DataReq {
        build_add_thread_request(session, input, None)
            .expect("request")
            .data
            .expect("data")
    }

    #[test]
    fn 发新帖请求字段() {
        let data = build(&logged_session(), &input());
        let common = data.common.expect("common");
        assert_eq!(common.bduss, "FAKE_BDUSS_FOR_TEST");
        assert_eq!(common.stoken, "FAKE_STOKEN_FOR_TEST");
        assert_eq!(common.tbs, "FAKE_TBS_FOR_TEST");
        // 业务常量（TiebaDesktop 固定值）
        assert_eq!(data.anonymous, "1");
        assert_eq!(data.entrance_type, "1");
        assert_eq!(data.call_from, "2");
        assert_eq!(data.vcode_tag, "12");
        assert_eq!(data.new_vcode, "1");
        // 定位与内容
        assert_eq!(data.fid, "52");
        assert_eq!(data.kw, "测试吧");
        assert_eq!(data.title, "标题");
        assert_eq!(data.content, "正文");
        assert_eq!(data.name_show, "测试昵称");
        assert_eq!(data.is_ntitle, "0");
        assert_eq!(data.is_question, 0);
        // 默认 ext（serde_json 的 Map 按 key 字典序输出，服务端按 JSON 解析、键序无关）
        assert_eq!(
            data.ext,
            r#"{"is_hide":0,"need_follow_forum":0,"need_image":0}"#
        );
    }

    #[test]
    fn 无标题模式与求助贴与主页隐藏() {
        let mut case = input();
        case.title = String::new();
        case.is_question = true;
        case.hide_in_homepage = true;
        case.content = "带图 #(pic,123,100,200) 正文".to_owned();
        case.content_statement = "原创声明".to_owned();
        let data = build(&logged_session(), &case);
        assert_eq!(data.is_ntitle, "1");
        assert_eq!(data.is_question, 1);
        assert_eq!(
            data.ext,
            r#"{"content_statement":"原创声明","is_hide":1,"need_follow_forum":0,"need_image":1}"#
        );
    }

    #[test]
    fn 吧内分区字段() {
        let mut case = input();
        case.tab = Some(ThreadTab {
            tab_name: "精品区".to_owned(),
            tab_id: 7,
        });
        let data = build(&logged_session(), &case);
        assert_eq!(data.tab_name, "精品区");
        assert_eq!(data.tab_id, "7");
        assert_eq!(data.is_general_tab, "1");
        // 不带分区时三个字段都不出现
        let data = build(&logged_session(), &input());
        assert!(data.tab_name.is_empty() && data.tab_id.is_empty());
    }

    #[test]
    fn 带验证码答案重发() {
        let answer = CaptchaAnswer {
            vcode: "abcd".to_owned(),
            vcode_md5: "md5".to_owned(),
            vcode_type: "4".to_owned(),
        };
        let data = build_add_thread_request(&logged_session(), &input(), Some(&answer))
            .expect("request")
            .data
            .expect("data");
        assert_eq!(data.vcode, "abcd");
        assert_eq!(data.vcode_md5, "md5");
        assert_eq!(data.vcode_type, "4");
        // 游客也能构造
        let data = build_add_thread_request(&Session::default(), &input(), None)
            .expect("request")
            .data
            .expect("data");
        assert!(data.common.expect("common").bduss.is_empty());
    }

    #[test]
    fn 发新帖入参校验() {
        let session = logged_session();
        let mut case = input();
        case.forum_id = 0;
        assert!(matches!(
            build_add_thread_request(&session, &case, None),
            Err(TiebaError::InvalidInput(_))
        ));
        let mut case = input();
        case.forum_name = " ".to_owned();
        assert!(matches!(
            build_add_thread_request(&session, &case, None),
            Err(TiebaError::InvalidInput(_))
        ));
        // 标题与正文同时为空：拒绝
        let mut case = input();
        case.title = " ".to_owned();
        case.content = String::new();
        assert!(matches!(
            build_add_thread_request(&session, &case, None),
            Err(TiebaError::InvalidInput(_))
        ));
        // 标题为空但正文非空：允许（无标题模式）
        let mut case = input();
        case.title = String::new();
        assert!(build_add_thread_request(&session, &case, None).is_ok());
        // 分区校验
        let mut case = input();
        case.tab = Some(ThreadTab {
            tab_name: String::new(),
            tab_id: 1,
        });
        assert!(matches!(
            build_add_thread_request(&session, &case, None),
            Err(TiebaError::InvalidInput(_))
        ));
        let mut case = input();
        case.tab = Some(ThreadTab {
            tab_name: "x".to_owned(),
            tab_id: 0,
        });
        assert!(matches!(
            build_add_thread_request(&session, &case, None),
            Err(TiebaError::InvalidInput(_))
        ));
        // 验证码答案缺项：拒绝
        let bad = CaptchaAnswer {
            vcode: String::new(),
            vcode_md5: "m".to_owned(),
            vcode_type: "4".to_owned(),
        };
        assert!(matches!(
            build_add_thread_request(&session, &input(), Some(&bad)),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 解析发新帖成功响应() {
        let response = tb::AddThreadResIdl {
            error: Some(tb::Error::default()),
            data: Some(tb::add_thread_res_idl::DataRes {
                tid: "900".to_owned(),
                pid: "1000".to_owned(),
                msg: "发送成功，待审核".to_owned(),
                anti_stat: Some(tb::Anti {
                    tbs: "NEW_TBS".to_owned(),
                    ..tb::Anti::default()
                }),
                ..tb::add_thread_res_idl::DataRes::default()
            }),
        };
        let outcome = parse_thread_response(response).expect("outcome");
        assert_eq!(
            outcome,
            PostOutcome::Posted {
                thread_id: 900,
                post_id: 1000,
                notice: "发送成功，待审核".to_owned(),
                fresh_tbs: Some("NEW_TBS".to_owned()),
            }
        );
    }

    #[test]
    fn 发新帖需要验证码() {
        let response = tb::AddThreadResIdl {
            error: Some(tb::Error {
                errorno: 6,
                errmsg: "请输入验证码".to_owned(),
            }),
            data: Some(tb::add_thread_res_idl::DataRes {
                info: Some(tb::PostAntiInfo {
                    need_vcode: "1".to_owned(),
                    vcode_md5: "md5".to_owned(),
                    vcode_type: "6".to_owned(),
                    ..tb::PostAntiInfo::default()
                }),
                ..tb::add_thread_res_idl::DataRes::default()
            }),
        };
        let outcome = parse_thread_response(response).expect("outcome");
        let PostOutcome::VerificationRequired { code, captcha, .. } = outcome else {
            panic!("应为 VerificationRequired");
        };
        assert_eq!(code, 6);
        assert!(captcha.is_some());
    }

    #[test]
    fn 发新帖普通错误与认不出的形态() {
        let response = tb::AddThreadResIdl {
            error: Some(tb::Error {
                errorno: 27,
                errmsg: "该吧不允许发帖".to_owned(),
            }),
            data: None,
        };
        let err = parse_thread_response(response).unwrap_err();
        assert!(matches!(err, TiebaError::Api { code: 27, .. }));
        // 成功但没有 data
        let response = tb::AddThreadResIdl {
            error: Some(tb::Error::default()),
            data: None,
        };
        assert!(matches!(
            parse_thread_response(response),
            Err(TiebaError::Decode(_))
        ));
        // 解不出 protobuf 字节
        let garbage = [0xffu8, 0xff, 0xff, 0x01];
        assert!(tb::AddThreadResIdl::decode(garbage.as_slice()).is_err());
    }
}
