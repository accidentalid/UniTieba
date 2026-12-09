//! 发帖类接口：回复（楼层 / 楼中楼）、发新帖、图片上传，以及统一的人机验证信号。
//!
//! 都是需要登录态与 tbs 的写操作；接口层不预拦游客，游客调用由服务端返回未登录错误。
//!
//! - 回复 [`reply::add_post`]：protobuf 通道 `/c/c/post/add?cmd=309731`，
//!   楼层回复与楼中楼共用同一接口，靠 `post_from` / `quote_id` / `sub_post_id` 区分
//!   （见 [`ReplyTarget`] 与 `reply.rs` 模块注释）；
//! - 发新帖 [`thread::create_thread`]：protobuf 通道 `/c/c/thread/add?cmd=309730`；
//! - 图片上传 [`upload::upload_image`]：`/c/s/uploadPicture`（multipart 表单）；
//! - 安全验证 [`captcha`]：网页交互验证（`vcode_type == "6"`，移植自 Oolong `CaptchaPage.kt`）
//!   与旧式字符验证码图片下载。
//!
//! 验证码 / 人机验证：响应里 `info.need_vcode == "1"` 或错误码 5 / 6 表示要验证码，
//! 227001 是账号安全验证，220009 / 3250017 / 3250020-3250024 是绑定手机、人脸等安全检查
//! （对照 Oolong `VerificationRequiredException.kt::writeResponseError`）。这些**不作为
//! 普通失败抛出**，而是以 [`PostOutcome::VerificationRequired`] 返回，带上重发时要回传的
//! [`CaptchaChallenge`]；调用方弹验证码框，用户完成后用 [`CaptchaAnswer`] 带码重发
//! （对照 Oolong `CaptchaAnswer` 的 vcode / md5 / type 三元组）。
//!
//! 请求与解析都是纯函数（`build_*` / `parse_*`），配离线单测；发送只经各文件的
//! `*_send` 一处。日志只记路径、cmd、字节数。
//!
//! 来源声明：Oolong（GPL-3.0）、TiebaDesktop（MIT）、aiotieba（The Unlicense）。

pub mod captcha;
pub mod image_prep;
pub mod reply;
pub mod thread;
pub mod upload;

use serde::{Deserialize, Serialize};

use crate::error::TiebaError;
use crate::proto::tb;

/// 回复目标：回复主题本身、回复某楼层、楼中楼内回复。
///
/// 三者共用 [`reply::add_post`] 一个接口（Oolong `ReplyTarget` 的形态）：
/// - `Thread`：`post_from="13"`，不带引用字段；
/// - `Floor`：`post_from="0"`，`quote_id` / `repostid` = 楼层 pid；
/// - `SubPost`：不带 `post_from`，`quote_id` / `repostid` = 楼层 pid，
///   `sub_post_id` = 楼中楼子回复 pid。
///
/// `reply_user_id` 是被定向回复的用户 uid（`reply_uid` 字段，可省略）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ReplyTarget {
    /// 回复主题本身（在末楼之后新增一层）。
    Thread,
    /// 回复主题下的某个楼层（引用该楼层新增一层）。
    #[serde(rename_all = "camelCase")]
    Floor {
        /// 被回复楼层的 pid。
        post_id: i64,
        /// 被定向回复的用户 uid（不 @ 具体的人时省略）。
        reply_user_id: Option<i64>,
    },
    /// 楼中楼内回复（回复某楼层里的某条子回复）。
    #[serde(rename_all = "camelCase")]
    SubPost {
        /// 子回复所在楼层的 pid。
        post_id: i64,
        /// 被回复的子回复 pid。
        sub_post_id: i64,
        /// 被定向回复的用户 uid（不 @ 具体的人时省略）。
        reply_user_id: Option<i64>,
    },
}

/// 回复输入（楼层与楼中楼共用）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReplyInput {
    /// 所在吧 id。
    pub forum_id: i64,
    /// 所在吧名（请求的 `kw`）。
    pub forum_name: String,
    /// 主题帖 id。
    pub thread_id: i64,
    /// 回复目标（主题 / 楼层 / 楼中楼）。
    pub target: ReplyTarget,
    /// 回复正文（图片以 `#(pic,picId,w,h)` 富文本片段内嵌）。
    pub content: String,
}

/// 发新帖输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NewThreadInput {
    /// 目标吧 id。
    pub forum_id: i64,
    /// 目标吧名（请求的 `kw`）。
    pub forum_name: String,
    /// 标题（可空；为空时按参考库发无标题模式 `is_ntitle="1"`）。
    pub title: String,
    /// 正文（图片以 `#(pic,picId,w,h)` 富文本片段内嵌）。
    pub content: String,
    /// 是否作为求助贴发布。
    pub is_question: bool,
    /// 是否在个人主页隐藏。
    pub hide_in_homepage: bool,
    /// 内容声明（如原创声明；空串不带，写进 ext）。
    pub content_statement: String,
    /// 吧内分区（可选）。
    pub tab: Option<ThreadTab>,
}

/// 吧内分区（发新帖可选）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadTab {
    /// 分区名称。
    pub tab_name: String,
    /// 分区 id。
    pub tab_id: i64,
}

/// 用户完成的验证答案：调用方拿到 [`CaptchaChallenge`]、用户通过验证后，
/// 带上它重发同一个请求（对照 Oolong `CaptchaAnswer`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaAnswer {
    /// 验证结果文本：字符验证码的用户输入，或滑块验证回调产生的 JSON 串。
    pub vcode: String,
    /// 服务端下发的验证码 md5（[`CaptchaChallenge::vcode_md5`] 原样回传）。
    pub vcode_md5: String,
    /// 服务端下发的验证码类型（[`CaptchaChallenge::vcode_type`] 原样回传）。
    pub vcode_type: String,
}

/// 需要完成的验证类型（对照 Oolong `VerificationChallenge` 的三个分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum VerificationKind {
    /// 验证码（错误码 5 / 6，或响应 `need_vcode == "1"`）。
    Captcha,
    /// 账号安全验证（错误码 227001）。
    AccountAccess,
    /// 其他安全检查：绑定手机、人脸识别等（错误码 220009 / 3250017 / 3250020-3250024）。
    Security,
}

/// 要求验证时服务端下发的验证参数，重发时经 [`CaptchaAnswer`] 回传。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaChallenge {
    /// 验证码 md5（重发时回填请求的 `vcode_md5`）。
    pub vcode_md5: String,
    /// 验证码类型（重发时回填请求的 `vcode_type`）。
    pub vcode_type: String,
    /// 旧式字符验证码的图片地址（新版滑块验证为空，配置在 [`CaptchaChallenge::extra`]）。
    pub pic_url: String,
    /// 滑块 / 拼图类验证的配置（图片与校验端点）。
    pub extra: Option<VcodeExtraInfo>,
}

/// 滑块 / 拼图类验证的配置（响应 `vcode_extra`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct VcodeExtraInfo {
    /// 文字验证码图片。
    pub text_img: String,
    /// 滑块验证背景图。
    pub slide_img: String,
    /// 验证结果校验端点。
    pub endpoint: String,
    /// 滑块验证成功图。
    pub success_img: String,
    /// 滑块验证的校验端点。
    pub slide_endpoint: String,
}

/// 发帖 / 回帖结果：成功，或服务端要求先完成人机验证。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PostOutcome {
    /// 发布成功。
    #[serde(rename_all = "camelCase")]
    Posted {
        /// 主题帖 id（回复时服务端回显，取不到时用入参的 thread_id）。
        thread_id: i64,
        /// 新楼层 / 楼中楼 / 新主题首楼的 pid。
        post_id: i64,
        /// 风控 / 审核提示文案（如「发送成功，待审核」；可为空）。
        notice: String,
        /// 服务端随响应刷新的 tbs（重发验证码时应换用；命令层拿它更新会话）。
        fresh_tbs: Option<String>,
    },
    /// 服务端要求先完成验证，带码重发（不是失败，不要走错误提示分支）。
    #[serde(rename_all = "camelCase")]
    VerificationRequired {
        /// 服务端的错误码（5 / 6 / 227001 / 220009 / 3250017 / 3250020-3250024 等）。
        code: i64,
        /// 服务端给的用户可读文案（为空时前端按 kind 给通用提示）。
        message: String,
        /// 需要完成的验证类型。
        verification: VerificationKind,
        /// 验证参数（`verification` 为 captcha 时有值；其余类型为 null）。
        captcha: Option<CaptchaChallenge>,
        /// 服务端随响应刷新的 tbs，带码重发前应换用（同 [`PostOutcome::Posted::fresh_tbs`]）。
        fresh_tbs: Option<String>,
    },
}

// ---------------------------------------------------------------------------
// 共用助手
// ---------------------------------------------------------------------------

/// 错误码 5 / 6：要求验证码（对照 Oolong `CAPTCHA_CODES`）。
pub(crate) fn is_captcha_code(code: i64) -> bool {
    code == 5 || code == 6
}

/// 错误码 227001：账号安全验证（对照 Oolong `ACCOUNT_ACCESS_CODE`）。
pub(crate) const ACCOUNT_ACCESS_CODE: i64 = 227001;

/// 其他安全检查的错误码（对照 Oolong `SECURITY_CODES`）。
pub(crate) const SECURITY_CODES: [i64; 7] =
    [220009, 3250017, 3250020, 3250021, 3250022, 3250023, 3250024];

/// 依据错误码与响应里的验证字段给出「需要验证」的结果；返回 `None` 表示不需要验证，
/// 交给调用方走成功 / 普通错误分支（对照 Oolong `writeResponseError` 的分支顺序）。
pub(crate) fn verification_outcome(
    code: i64,
    message: &str,
    need_vcode: bool,
    challenge: CaptchaChallenge,
    fresh_tbs: Option<String>,
) -> Option<PostOutcome> {
    if need_vcode || is_captcha_code(code) {
        let captcha = (!challenge.vcode_md5.is_empty()
            || !challenge.pic_url.is_empty()
            || challenge.extra.is_some())
        .then_some(challenge);
        return Some(PostOutcome::VerificationRequired {
            code,
            message: message.to_owned(),
            verification: VerificationKind::Captcha,
            captcha,
            fresh_tbs,
        });
    }
    if code == ACCOUNT_ACCESS_CODE {
        return Some(PostOutcome::VerificationRequired {
            code,
            message: message.to_owned(),
            verification: VerificationKind::AccountAccess,
            captcha: None,
            fresh_tbs,
        });
    }
    if SECURITY_CODES.contains(&code) {
        return Some(PostOutcome::VerificationRequired {
            code,
            message: message.to_owned(),
            verification: VerificationKind::Security,
            captcha: None,
            fresh_tbs,
        });
    }
    None
}

/// 响应里的用户可读文案：`msg` / `pre_msg` / `ext_msg` 拼接（空段跳过）。
pub(crate) fn join_notices(data_msg: &str, pre_msg: &str, ext_msg: &str) -> String {
    [data_msg, pre_msg, ext_msg]
        .into_iter()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("；")
}

/// 从响应的风控字段提取验证参数（对照 Oolong `checkResponse` 的取法）：
/// 先取 `info`（PostAntiInfo）里的，没有再取 `anti`（VcodeInfo）里的，都取不到为默认值。
pub(crate) fn extract_challenge(
    info: Option<&tb::PostAntiInfo>,
    anti: Option<&tb::VcodeInfo>,
) -> CaptchaChallenge {
    if let Some(info) = info
        && !info.vcode_md5.is_empty()
    {
        return CaptchaChallenge {
            vcode_md5: info.vcode_md5.clone(),
            vcode_type: info.vcode_type.clone(),
            pic_url: info.vcode_pic_url.clone(),
            extra: extra_info(info.vcode_extra.as_ref()),
        };
    }
    if let Some(anti) = anti
        && !anti.vcode_md5.is_empty()
    {
        return CaptchaChallenge {
            vcode_md5: anti.vcode_md5.clone(),
            vcode_type: anti.vcode_type.clone(),
            pic_url: anti.vcode_pic_url.clone(),
            extra: extra_info(anti.vcode_extra.as_ref()),
        };
    }
    CaptchaChallenge::default()
}

/// proto 的 `VcodeExtra` 转 DTO（`None` 保持 `None`）。
fn extra_info(extra: Option<&tb::VcodeExtra>) -> Option<VcodeExtraInfo> {
    extra.map(|extra| VcodeExtraInfo {
        text_img: extra.textimg.clone(),
        slide_img: extra.slideimg.clone(),
        endpoint: extra.endpoint.clone(),
        success_img: extra.successimg.clone(),
        slide_endpoint: extra.slideendpoint.clone(),
    })
}

/// 字符串形态的 id 转 i64（服务端以字符串下发 tid / pid）；解析失败归为响应异常。
pub(crate) fn parse_id(raw: &str, what: &str) -> Result<i64, TiebaError> {
    raw.trim()
        .parse::<i64>()
        .map_err(|_| TiebaError::Decode(format!("响应 {what} 无法识别: {raw}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 验证码信号分类() {
        // need_vcode="1" 即使错误码为 0 也要验证
        let outcome =
            verification_outcome(0, "", true, CaptchaChallenge::default(), None).expect("要验证");
        assert!(matches!(
            outcome,
            PostOutcome::VerificationRequired {
                verification: VerificationKind::Captcha,
                ..
            }
        ));
        // 错误码 5 / 6
        for code in [5, 6] {
            let outcome = verification_outcome(
                code,
                "请输入验证码",
                false,
                CaptchaChallenge {
                    vcode_md5: "md5".to_owned(),
                    vcode_type: "6".to_owned(),
                    pic_url: "https://pic".to_owned(),
                    extra: None,
                },
                None,
            )
            .expect("要验证");
            let PostOutcome::VerificationRequired { captcha, .. } = outcome else {
                panic!("应为 VerificationRequired");
            };
            let captcha = captcha.expect("有验证参数");
            assert_eq!(captcha.vcode_md5, "md5");
            assert_eq!(captcha.vcode_type, "6");
        }
        // 没有任何验证字段时 captcha 为 null（前端只提示「需要安全验证」）
        let outcome =
            verification_outcome(6, "", false, CaptchaChallenge::default(), None).expect("要验证");
        let PostOutcome::VerificationRequired { captcha, .. } = outcome else {
            panic!("应为 VerificationRequired");
        };
        assert!(captcha.is_none());
        // 普通错误码不走验证分支
        assert!(
            verification_outcome(4, "吧不存在", false, CaptchaChallenge::default(), None).is_none()
        );
        assert!(verification_outcome(0, "", false, CaptchaChallenge::default(), None).is_none());
    }

    #[test]
    fn 账号安全与其他安全检查分类() {
        let outcome = verification_outcome(227001, "", false, CaptchaChallenge::default(), None)
            .expect("227001 要验证");
        let PostOutcome::VerificationRequired {
            verification,
            captcha,
            fresh_tbs,
            ..
        } = outcome
        else {
            panic!("应为 VerificationRequired");
        };
        assert_eq!(verification, VerificationKind::AccountAccess);
        assert!(captcha.is_none());
        assert_eq!(fresh_tbs, None);
        for code in SECURITY_CODES {
            let outcome = verification_outcome(code, "", false, CaptchaChallenge::default(), None)
                .unwrap_or_else(|| panic!("{code} 要验证"));
            let PostOutcome::VerificationRequired { verification, .. } = outcome else {
                panic!("{code} 应为 VerificationRequired");
            };
            assert_eq!(verification, VerificationKind::Security);
        }
    }

    #[test]
    fn 提示文案拼接() {
        assert_eq!(join_notices("发送成功", "", "待审核"), "发送成功；待审核");
        assert_eq!(join_notices("", "", ""), "");
    }

    #[test]
    fn 提取验证参数先info后anti() {
        // info 优先
        let info = tb::PostAntiInfo {
            need_vcode: "1".to_owned(),
            vcode_md5: "md5-info".to_owned(),
            vcode_type: "6".to_owned(),
            vcode_pic_url: String::new(),
            vcode_extra: Some(tb::VcodeExtra {
                slideimg: "slide.png".to_owned(),
                ..tb::VcodeExtra::default()
            }),
        };
        let anti = tb::VcodeInfo {
            vcode_md5: "md5-anti".to_owned(),
            ..tb::VcodeInfo::default()
        };
        let challenge = extract_challenge(Some(&info), Some(&anti));
        assert_eq!(challenge.vcode_md5, "md5-info");
        assert_eq!(
            challenge
                .extra
                .as_ref()
                .map(|extra| extra.slide_img.as_str()),
            Some("slide.png")
        );
        // info 里 md5 为空时退回 anti
        let challenge = extract_challenge(Some(&tb::PostAntiInfo::default()), Some(&anti));
        assert_eq!(challenge.vcode_md5, "md5-anti");
        // 都没有：默认值
        assert_eq!(extract_challenge(None, None), CaptchaChallenge::default());
    }

    /// DTO 的 serde 输出保持 camelCase 且带 kind 标签（前端绑定依赖这一点）。
    #[test]
    fn post_outcome序列化形态() {
        let posted = PostOutcome::Posted {
            thread_id: 1,
            post_id: 2,
            notice: "待审核".to_owned(),
            fresh_tbs: None,
        };
        let text = serde_json::to_string(&posted).expect("serialize");
        assert_eq!(
            text,
            r#"{"kind":"posted","threadId":1,"postId":2,"notice":"待审核","freshTbs":null}"#
        );
        let required = PostOutcome::VerificationRequired {
            code: 5,
            message: "需要验证".to_owned(),
            verification: VerificationKind::Captcha,
            captcha: Some(CaptchaChallenge {
                vcode_md5: "md5".to_owned(),
                vcode_type: "6".to_owned(),
                pic_url: "https://pic".to_owned(),
                extra: None,
            }),
            fresh_tbs: None,
        };
        let text = serde_json::to_string(&required).expect("serialize");
        assert!(text.contains(r#""kind":"verificationRequired""#));
        assert!(text.contains(r#""verification":"captcha""#));
        assert!(text.contains(r#""vcodeMd5":"md5""#));
    }

    /// 入参的 serde 形态：外部标签 + 变体内字段 camelCase（前端绑定依赖这一点）。
    #[test]
    fn reply_target序列化形态() {
        let target = ReplyTarget::SubPost {
            post_id: 50,
            sub_post_id: 60,
            reply_user_id: Some(7),
        };
        let text = serde_json::to_string(&target).expect("serialize");
        assert_eq!(
            text,
            r#"{"subPost":{"postId":50,"subPostId":60,"replyUserId":7}}"#
        );
        let parsed: ReplyTarget =
            serde_json::from_str(r#"{"floor":{"postId":3,"replyUserId":null}}"#)
                .expect("deserialize");
        assert_eq!(
            parsed,
            ReplyTarget::Floor {
                post_id: 3,
                reply_user_id: None
            }
        );
        let parsed: ReplyTarget = serde_json::from_str(r#""thread""#).expect("deserialize");
        assert_eq!(parsed, ReplyTarget::Thread);
    }

    #[test]
    fn 字符串id解析() {
        assert_eq!(parse_id("123", "pid").unwrap(), 123);
        assert_eq!(parse_id(" 456 ", "pid").unwrap(), 456);
        assert!(matches!(parse_id("abc", "pid"), Err(TiebaError::Decode(_))));
        assert!(matches!(parse_id("", "pid"), Err(TiebaError::Decode(_))));
    }
}
