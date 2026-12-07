//! 内容碎片归一化：把 `PbContent` 列表解析成前端可渲染的 [`ContentFragment`]。
//!
//! 类型分派与字段取值对照 aiotieba `api/_classdef/contents.py` 与
//! `api/get_posts/_classdef.py` 的 `Contents_p` / `Contents_c`（The Unlicense）：
//! - 文本 0 / 电话号 9 / 话题 18 / 百科词条 27 / 梗百科 40 → text
//! - 表情 2 / 11 → emoji；图像 3 / 20 → image；@ 4 → at；链接 1 → link
//! - 音频 10 → voice；视频 5 → video；贴吧 plus 35 / 36 / 37 → tiebaPlus
//! - 过期 tiebaplus 34、投票 52 直接跳过；其余未知类型也跳过（aiotieba 包成
//!   FragUnknown，前端无法渲染，这里同样丢弃）
//!
//! 图片多尺寸 URL：小图取 `cdn_src`（宽 720）、大图取 `big_cdn_src`（宽 960）、
//! 原图取 `origin_src`；字段缺失时按 aiotieba `client.py::hash2image` 的
//! 拼法从图床 hash 重建（`imgsrc.baidu.com/forum/w=720|w=960|pic/item/{hash}.jpg`，
//! 协议用 https）。

use serde::Serialize;
use url::Url;

use crate::proto::tb;

/// 帖子 / 楼中楼里的一条内容碎片。
///
/// 经 serde 内部 tag 序列化成 `{ type: "text" | "emoji" | …, … }`，
/// 前端按 `type` 分支渲染；各字段同样序列化为 camelCase。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ContentFragment {
    /// 纯文本（含电话号、话题、百科词条、梗百科）。
    #[serde(rename_all = "camelCase")]
    Text {
        /// 文本内容。
        text: String,
    },
    /// 表情。
    #[serde(rename_all = "camelCase")]
    Emoji {
        /// 表情图片 id。
        id: String,
        /// 表情描述。
        desc: String,
    },
    /// 图片。
    #[serde(rename_all = "camelCase")]
    Image {
        /// 宽 720 的缩略图 URL。
        url720: String,
        /// 宽 960 的大图 URL。
        url960: String,
        /// 原图 URL。
        url_origin: String,
        /// 原图字节数（服务端没给时为 0）。
        origin_size: u64,
        /// 客户端预览显示宽度。
        show_width: u32,
        /// 客户端预览显示高度。
        show_height: u32,
        /// 百度图床 hash（取不到时为空串）。
        hash: String,
    },
    /// @ 某人。
    #[serde(rename_all = "camelCase")]
    At {
        /// 被 @ 用户的昵称（含 @）。
        text: String,
        /// 被 @ 用户的 user_id。
        user_id: i64,
        /// 被 @ 用户的 portrait。
        portrait: String,
    },
    /// 链接。
    #[serde(rename_all = "camelCase")]
    Link {
        /// 原链接（界面展示文本）。
        text: String,
        /// 链接标题。
        title: String,
        /// 原样 URL。
        raw_url: String,
        /// 去掉 `/mo/q/checkurl` 包裹后的真实跳转地址；非外部包裹时与 raw_url 相同。
        url: String,
        /// 是否是被 `/mo/q/checkurl` 包裹的外部链接。
        is_external: bool,
    },
    /// 视频。
    #[serde(rename_all = "camelCase")]
    Video {
        /// 视频链接。
        src: String,
        /// 封面链接。
        cover_src: String,
        /// 视频长度（秒）。
        duration: u32,
        /// 视频宽度。
        width: u32,
        /// 视频高度。
        height: u32,
        /// 浏览次数。
        view_num: i32,
    },
    /// 语音。
    #[serde(rename_all = "camelCase")]
    Voice {
        /// 音频 md5。
        md5: String,
        /// 音频长度（秒）。
        duration: f64,
    },
    /// 贴吧 plus 广告。
    #[serde(rename_all = "camelCase")]
    TiebaPlus {
        /// 广告描述文本。
        text: String,
        /// 广告跳转链接。
        url: String,
    },
}

/// 用户信息卡片（看帖页共用，对照 aiotieba `UserInfo_p` / `UserInfo_c` 的常用字段）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserCard {
    /// user_id。
    pub user_id: i64,
    /// portrait（头像标识，已去掉尾部 `?` 附加串）。
    pub portrait: String,
    /// 用户名。
    pub user_name: String,
    /// 新版昵称。
    pub nick_name: String,
    /// 用户等级。
    pub level: i32,
    /// 性别（0 未知 / 1 男 / 2 女）。
    pub gender: i32,
    /// ip 归属地（服务端没给时为空串）。
    pub ip_address: String,
    /// 印记信息。
    pub icons: Vec<String>,
    /// 是否吧务。
    pub is_bawu: bool,
    /// 是否会员。
    pub is_vip: bool,
}

impl UserCard {
    /// 展示名：昵称优先，没有昵称时用用户名（与 aiotieba `show_name` 一致）。
    pub fn show_name(&self) -> String {
        if self.nick_name.is_empty() {
            self.user_name.clone()
        } else {
            self.nick_name.clone()
        }
    }
}

/// 从 proto `User` 解析用户卡片。
pub(crate) fn build_user(user: &tb::User) -> UserCard {
    UserCard {
        user_id: user.id,
        portrait: strip_portrait_query(&user.portrait),
        user_name: user.name.clone(),
        nick_name: user.name_show.clone(),
        level: user.level_id,
        gender: user.gender,
        ip_address: user.ip_address.clone(),
        icons: user
            .iconinfo
            .iter()
            .filter(|icon| !icon.name.is_empty())
            .map(|icon| icon.name.clone())
            .collect(),
        is_bawu: user.is_bawu != 0,
        is_vip: user.is_mem != 0,
    }
}

/// portrait 尾部常带 `?<holographic 判定串>` 共 13 个字符，去掉它。
/// aiotieba 是 `portrait[:-13]`，这里按 `?` 位置截断，语义相同且更稳。
pub(crate) fn strip_portrait_query(portrait: &str) -> String {
    match portrait.find('?') {
        Some(pos) => portrait[..pos].to_owned(),
        None => portrait.to_owned(),
    }
}

/// 吧信息卡片（对照 aiotieba `Forum_p`；PbPage / PbFloor 响应里的
/// SimpleForum 不带头像字段，头像需另查吧信息）。
#[derive(Debug, Clone, Default, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumCard {
    /// 吧 id（fid）。
    pub id: i64,
    /// 吧名。
    pub name: String,
    /// 一级分类。
    pub category: String,
    /// 二级分类。
    pub subcategory: String,
    /// 吧会员数。
    pub member_num: i32,
    /// 发帖数。
    pub post_num: i32,
}

/// 从 proto `SimpleForum` 解析吧卡片。
pub(crate) fn build_forum(forum: &tb::SimpleForum) -> ForumCard {
    ForumCard {
        id: forum.id,
        name: forum.name.clone(),
        category: forum.first_class.clone(),
        subcategory: forum.second_class.clone(),
        member_num: forum.member_num,
        post_num: forum.post_num,
    }
}

/// 楼层小尾巴文本：`signature.content` 里 type==0 的文本拼接
/// （对照 aiotieba `Post.sign`）。
pub(crate) fn signature_text(post: &tb::Post) -> String {
    post.signature
        .as_ref()
        .map_or_else(String::new, |signature| {
            signature
                .content
                .iter()
                .filter(|content| content.r#type == 0)
                .map(|content| content.text.as_str())
                .collect()
        })
}

/// 把 `PbContent` 列表归一化为碎片列表（见模块文档的类型分派表）。
pub fn build_fragments(contents: &[tb::PbContent]) -> Vec<ContentFragment> {
    contents.iter().filter_map(build_fragment).collect()
}

/// 单个碎片的归一化；返回 `None` 表示该类型跳过（34 / 52 / 未知类型）。
fn build_fragment(content: &tb::PbContent) -> Option<ContentFragment> {
    match content.r#type {
        // 0 纯文本 9 电话号 18 话题 27 百科词条 40 梗百科
        0 | 9 | 18 | 27 | 40 => Some(ContentFragment::Text {
            text: content.text.clone(),
        }),
        // 2 / 11 表情
        2 | 11 => Some(ContentFragment::Emoji {
            id: content.text.clone(),
            desc: content.c.clone(),
        }),
        // 3 / 20 图片
        3 | 20 => {
            let hash = image_hash(&content.cdn_src);
            Some(ContentFragment::Image {
                url720: with_fallback(&content.cdn_src, &hash, 720),
                url960: with_fallback(&content.big_cdn_src, &hash, 960),
                url_origin: with_fallback(&content.origin_src, &hash, 0),
                origin_size: u64::from(content.origin_size),
                show_width: show_size(&content.bsize).0,
                show_height: show_size(&content.bsize).1,
                hash,
            })
        }
        // @ 碎片
        4 => Some(ContentFragment::At {
            text: content.text.clone(),
            user_id: content.uid,
            portrait: strip_portrait_query(&content.portrait),
        }),
        // 链接
        1 => {
            let raw = content.link.clone();
            let (url, is_external) = unwrap_checkurl(&raw);
            Some(ContentFragment::Link {
                text: raw.clone(),
                title: content.text.clone(),
                raw_url: raw,
                url,
                is_external,
            })
        }
        // 语音
        10 => Some(ContentFragment::Voice {
            md5: content.voice_md5.clone(),
            duration: f64::from(content.during_time) / 1000.0,
        }),
        // 视频
        5 => Some(ContentFragment::Video {
            src: content.link.clone(),
            cover_src: content.src.clone(),
            duration: content.during_time,
            width: content.width,
            height: content.height,
            view_num: content.count,
        }),
        // 35 / 36 / 37 贴吧 plus 广告
        35..=37 => {
            let info = content.tiebaplus_info.clone().unwrap_or_default();
            Some(ContentFragment::TiebaPlus {
                text: info.desc,
                url: info.jump_url,
            })
        }
        // 34 过期 tiebaplus / 52 投票（本轮不做投票贴）
        34 | 52 => None,
        // 其余未知类型跳过
        _ => None,
    }
}

/// 纯文本摘要：按顺序拼接文本 / @ / 链接 / 广告碎片的展示文本
/// （对照 aiotieba `Contents.text`，其中 at / link / tiebaplus 也计入 texts）。
pub fn fragments_text(fragments: &[ContentFragment]) -> String {
    fragments
        .iter()
        .map(|fragment| match fragment {
            ContentFragment::Text { text } => text.clone(),
            ContentFragment::At { text, .. } => text.clone(),
            ContentFragment::Link { text, .. } => text.clone(),
            ContentFragment::TiebaPlus { text, .. } => text.clone(),
            _ => String::new(),
        })
        .collect()
}

/// 从图片 URL 里提取百度图床 hash（对照 aiotieba 的 `/([a-z0-9]{32,})\.` 正则）。
pub(crate) fn image_hash(src: &str) -> String {
    let bytes = src.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte != b'/' {
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < bytes.len() && matches!(bytes[end], b'a'..=b'z' | b'0'..=b'9') {
            end += 1;
        }
        if end - start >= 32 && bytes.get(end) == Some(&b'.') {
            return src[start..end].to_owned();
        }
    }
    String::new()
}

/// 按 hash2image 的拼法重建指定宽度的图床 URL；`width = 0` 表示原图。
pub(crate) fn hash_url(hash: &str, width: u32) -> String {
    if width == 0 {
        format!("https://imgsrc.baidu.com/forum/pic/item/{hash}.jpg")
    } else {
        format!("https://imgsrc.baidu.com/forum/w={width};q=60;g=0/sign=__/{hash}.jpg")
    }
}

/// proto 字段非空时用它，否则用 hash 重建的 URL（hash 也取不到时留空）。
fn with_fallback(proto_url: &str, hash: &str, width: u32) -> String {
    if !proto_url.is_empty() {
        return proto_url.to_owned();
    }
    if hash.is_empty() {
        return String::new();
    }
    hash_url(hash, width)
}

/// `bsize` 是 `"宽,高"` 文本，解析成 `(宽, 高)`，解析失败按 0。
fn show_size(bsize: &str) -> (u32, u32) {
    let (w, h) = match bsize.split_once(',') {
        Some((w, h)) => (w, h),
        None => (bsize, ""),
    };
    (w.trim().parse().unwrap_or(0), h.trim().parse().unwrap_or(0))
}

/// 链接若是 `/mo/q/checkurl?url=…` 包裹的外部链接，解出真实地址。
/// 对照 aiotieba `FragLink.is_external` / `FragLink.url`。
fn unwrap_checkurl(raw: &str) -> (String, bool) {
    let Ok(parsed) = Url::parse(raw) else {
        return (raw.to_owned(), false);
    };
    if parsed.path() != "/mo/q/checkurl" {
        return (raw.to_owned(), false);
    }
    match parsed
        .query_pairs()
        .find(|(key, _)| key == "url")
        .map(|(_, value)| value.into_owned())
    {
        Some(url) => (url, true),
        None => (raw.to_owned(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 快速构造一个 PbContent。
    fn content(kind: u32) -> tb::PbContent {
        tb::PbContent {
            r#type: kind,
            ..tb::PbContent::default()
        }
    }

    #[test]
    fn 文本类类型归一为text() {
        let frags = build_fragments(&[
            content(0),
            content(9),
            content(18),
            content(27),
            content(40),
        ]);
        assert_eq!(frags.len(), 5);
        for frag in &frags {
            assert!(matches!(frag, ContentFragment::Text { .. }));
        }
    }

    #[test]
    fn 表情与图片与语音与视频() {
        let mut emoji = content(2);
        emoji.text = "shade".to_owned();
        emoji.c = "滑稽".to_owned();

        let mut img = content(3);
        img.cdn_src =
            "http://imgsrc.baidu.com/forum/w=720;q=60/sign=__/0123456789abcdef0123456789abcdef.jpg"
                .to_owned();
        img.big_cdn_src =
            "http://imgsrc.baidu.com/forum/w=960;q=60/sign=__/0123456789abcdef0123456789abcdef.jpg"
                .to_owned();
        img.origin_src =
            "https://imgsrc.baidu.com/forum/pic/item/0123456789abcdef0123456789abcdef.jpg"
                .to_owned();
        img.origin_size = 1024;
        img.bsize = "540,720".to_owned();

        let mut voice = content(10);
        voice.voice_md5 = "abc".to_owned();
        voice.during_time = 1500;

        let mut video = content(5);
        video.link = "https://v.baidu.com/x.mp4".to_owned();
        video.src = "https://v.baidu.com/cover.jpg".to_owned();
        video.during_time = 30;
        video.width = 1280;
        video.height = 720;
        video.count = 99;

        let frags = build_fragments(&[emoji, img, voice, video]);
        assert_eq!(frags.len(), 4);
        assert!(matches!(
            &frags[0],
            ContentFragment::Emoji { id, desc } if id == "shade" && desc == "滑稽"
        ));
        let ContentFragment::Image {
            url720,
            url960,
            url_origin,
            origin_size,
            show_width,
            show_height,
            hash,
        } = &frags[1]
        else {
            panic!("应为 image 碎片");
        };
        assert!(url720.starts_with("http://imgsrc.baidu.com/forum/w=720"));
        assert!(url960.starts_with("http://imgsrc.baidu.com/forum/w=960"));
        assert!(url_origin.starts_with("https://imgsrc.baidu.com/forum/pic/item"));
        assert_eq!(*origin_size, 1024);
        assert_eq!(*show_width, 540);
        assert_eq!(*show_height, 720);
        assert_eq!(hash, "0123456789abcdef0123456789abcdef");
        assert!(matches!(
            &frags[2],
            ContentFragment::Voice { md5, duration } if md5 == "abc" && (*duration - 1.5).abs() < 1e-9
        ));
        assert!(matches!(
            &frags[3],
            ContentFragment::Video { width, height, view_num, .. }
                if *width == 1280 && *height == 720 && *view_num == 99
        ));
    }

    #[test]
    fn 图片字段缺失时按hash重建多尺寸url() {
        let mut img = content(20);
        img.cdn_src =
            "http://imgsrc.baidu.com/forum/w=720;q=60/sign=__/ffffffffffffffffffffffffffffffff.jpg"
                .to_owned();
        // big_cdn_src / origin_src 为空
        let frag = build_fragments(&[img]).remove(0);
        let ContentFragment::Image {
            url720,
            url960,
            url_origin,
            ..
        } = frag
        else {
            panic!("应为 image 碎片");
        };
        assert!(url720.starts_with("http://"));
        assert_eq!(
            url960,
            "https://imgsrc.baidu.com/forum/w=960;q=60;g=0/sign=__/ffffffffffffffffffffffffffffffff.jpg"
        );
        assert_eq!(
            url_origin,
            "https://imgsrc.baidu.com/forum/pic/item/ffffffffffffffffffffffffffffffff.jpg"
        );
    }

    #[test]
    fn at与tiebaplus与跳过类型() {
        let mut at = content(4);
        at.text = "@某人".to_owned();
        at.uid = 42;
        at.portrait = "tb.1.abcd?holographic=1".to_owned();

        let mut plus = content(35);
        plus.tiebaplus_info = Some(tb::pb_content::TiebaPlusInfo {
            desc: "广告".to_owned(),
            jump_url: "https://tiebaplus.baidu.com/x".to_owned(),
            ..Default::default()
        });

        let frags = build_fragments(&[at, plus, content(34), content(52), content(99)]);
        assert_eq!(frags.len(), 2);
        assert!(matches!(
            &frags[0],
            ContentFragment::At { text, user_id, portrait }
                if text == "@某人" && *user_id == 42 && portrait == "tb.1.abcd"
        ));
        assert!(matches!(
            &frags[1],
            ContentFragment::TiebaPlus { text, url } if text == "广告" && url == "https://tiebaplus.baidu.com/x"
        ));
    }

    #[test]
    fn checkurl包裹的链接解出真实地址() {
        let mut link = content(1);
        link.link = "https://tiebac.baidu.com/mo/q/checkurl?url=https%3A%2F%2Fexample.com%2Fpage"
            .to_owned();
        link.text = "示例".to_owned();
        let frag = build_fragments(&[link]).remove(0);
        let ContentFragment::Link {
            text,
            title,
            raw_url,
            url,
            is_external,
        } = frag
        else {
            panic!("应为 link 碎片");
        };
        assert_eq!(
            text,
            "https://tiebac.baidu.com/mo/q/checkurl?url=https%3A%2F%2Fexample.com%2Fpage"
        );
        assert_eq!(title, "示例");
        assert_eq!(raw_url, text);
        assert!(is_external);
        assert_eq!(url, "https://example.com/page");

        // 站内链接不解包
        let mut inner = content(1);
        inner.link = "https://tieba.baidu.com/p/123".to_owned();
        let frag = build_fragments(&[inner]).remove(0);
        let ContentFragment::Link {
            url, is_external, ..
        } = frag
        else {
            panic!("应为 link 碎片");
        };
        assert!(!is_external);
        assert_eq!(url, "https://tieba.baidu.com/p/123");
    }

    #[test]
    fn 纯文本摘要只拼可读文本() {
        let mut at = content(4);
        at.text = "@张三".to_owned();
        let mut text = content(0);
        text.text = "你好".to_owned();
        let mut plus = content(37);
        plus.tiebaplus_info = Some(tb::pb_content::TiebaPlusInfo {
            desc: "推广".to_owned(),
            ..Default::default()
        });
        let mut emoji = content(11);
        emoji.text = "shade".to_owned();

        let frags = build_fragments(&[text, at, emoji, plus]);
        assert_eq!(fragments_text(&frags), "你好@张三推广");
    }

    #[test]
    fn 用户卡片解析与portrait清洗() {
        let user = tb::User {
            id: 7,
            name: "username".to_owned(),
            name_show: "昵称".to_owned(),
            portrait: "tb.1.x?holographic=2".to_owned(),
            level_id: 12,
            gender: 1,
            ip_address: "山东".to_owned(),
            is_mem: 1,
            is_bawu: 1,
            iconinfo: vec![
                tb::user::Icon {
                    name: "dol".to_owned(),
                },
                tb::user::Icon {
                    name: String::new(),
                },
            ],
            ..tb::User::default()
        };
        let card = build_user(&user);
        assert_eq!(card.user_id, 7);
        assert_eq!(card.portrait, "tb.1.x");
        assert_eq!(card.show_name(), "昵称");
        assert_eq!(card.icons, vec!["dol".to_owned()]);
        assert!(card.is_vip && card.is_bawu);
        // 没有昵称时展示名退回用户名
        let mut no_nick = user;
        no_nick.name_show = String::new();
        assert_eq!(build_user(&no_nick).show_name(), "username");
    }

    #[test]
    fn 吧卡片解析() {
        let forum = tb::SimpleForum {
            id: 3056531,
            name: "csgo".to_owned(),
            first_class: "游戏".to_owned(),
            second_class: "射击".to_owned(),
            member_num: 100,
            post_num: 200,
            ..Default::default()
        };
        let card = build_forum(&forum);
        assert_eq!(card.id, 3056531);
        assert_eq!(card.name, "csgo");
        assert_eq!(card.category, "游戏");
        assert_eq!(card.member_num, 100);
    }

    #[test]
    fn bsize解析() {
        assert_eq!(show_size("540,720"), (540, 720));
        assert_eq!(show_size("540"), (540, 0));
        assert_eq!(show_size(""), (0, 0));
        assert_eq!(show_size("a,b"), (0, 0));
    }

    #[test]
    fn imagehash正则语义() {
        assert_eq!(
            image_hash(
                "http://imgsrc.baidu.com/forum/w=720;q=60/sign=__/0123456789abcdef0123456789abcdef.jpg"
            ),
            "0123456789abcdef0123456789abcdef"
        );
        // 不足 32 位不取
        assert_eq!(image_hash("http://imgsrc.baidu.com/abc.jpg"), "");
        assert_eq!(image_hash(""), "");
    }
}
