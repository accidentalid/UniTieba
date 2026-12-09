//! 吧主题帖列表接口 `get_threads`（cmd=301001，protobuf 通道，游客可读）。
//!
//! 必须使用旧版客户端版本号（[`crate::consts::LEGACY_VERSION`]），
//! 否则部分吧的响应会变成 KV 灰度格式。
//! 请求字段与解析方式对照 aiotieba `api/get_threads`（The Unlicense）。
//!
//! 分页注意：带置顶帖的吧，首页可能返回少于 `rn` 的条数（实测 19/20、29/30、48/50），
//! 后续页为满页；活跃吧相邻两页之间还可能重复。调用方以响应里的 `has_more` 判断
//! 是否还有下一页，追加时按 tid 去重，不要用「不满一页」推断到底。

use std::collections::HashMap;

use prost::Message;
use serde::{Deserialize, Serialize};

use crate::api::feeds::{origin_thumbnails_of, summary_of, thumbnails_of};
use crate::api::posting::ThreadTab;
use crate::consts::LEGACY_VERSION;
use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::proto::tb;
use crate::session::Session;

/// `get_threads` 的命令号。
const CMD: u32 = 301001;

/// 接口路径。
const PATH: &str = "/c/f/frs/page";

/// 协议允许的单页条数范围。
const PAGE_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=100;

/// 主题帖排序方式（取值对照 aiotieba `enums.ThreadSortType`）。
///
/// 传给前端时序列化为 `"reply"` / `"create"` / `"hot"`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ThreadSort {
    /// 按回复时间。
    Reply = 6,
    /// 按发布时间。
    Create = 1,
    /// 热门排序。
    Hot = 3,
}

// 以下 DTO 同时是前端的类型定义（经 tauri-specta 导出到 src/bindings.ts）：
// 字段一律 camelCase，specta 跟随 serde 的重命名规则。

/// 吧基本信息。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForumInfo {
    /// 吧 id（fid）。
    pub id: i64,
    /// 吧名。
    pub name: String,
}

/// 分页信息。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    /// 当前页码（从 1 起）。
    pub current_page: u32,
    /// 吧内总帖数。
    pub total_count: u32,
    /// 总页数。
    pub total_page: u32,
    /// 是否还有下一页。
    pub has_more: bool,
    /// 是否有上一页。
    pub has_prev: bool,
}

/// 主题帖摘要（最小归一化结构，完整 DTO 以后再设计）。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadBrief {
    /// 帖子 id（tid）。
    pub id: i64,
    /// 标题（为空时以首楼文本兜底）。
    pub title: String,
    /// 回复数。
    pub reply_num: i32,
    /// 浏览数。
    pub view_num: i32,
    /// 点赞数。
    pub agree: i64,
    /// 是否精华帖。
    pub is_good: bool,
    /// 是否置顶帖。
    pub is_top: bool,
    /// 创建时间（Unix 秒）。
    pub create_time: i64,
    /// 最后回复时间（Unix 秒）。
    pub last_time: i64,
    /// 作者 id。
    pub author_id: i64,
    /// 作者展示名：昵称优先，没有昵称时用用户名（与 aiotieba 的 `show_name` 一致）。
    pub author_name: String,
    /// 作者头像 portrait 标识（取不到为空串，前端拼头像地址）。
    pub author_portrait: String,
    /// 摘要（首楼文本；没有首楼内容时取 `rich_abstract`）。
    pub summary: String,
    /// 缩略图地址（图片帖的图片；视频帖为封面）。
    pub thumbnails: Vec<String>,
    /// 高清/原图预览地址（大图看图器 / 悬停预览用）。
    pub origin_thumbnails: Vec<String>,
}

/// 吧主题帖列表页。
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThreadPage {
    /// 吧信息。
    pub forum: ForumInfo,
    /// 分页信息。
    pub page: PageInfo,
    /// 本页帖子。
    pub threads: Vec<ThreadBrief>,
}

/// 拉取指定吧的主题帖列表。
///
/// `page` 从 1 起；协议里第 1 页的 `pn` 传 0。
/// 公共请求参数统一经 [`Session::common_req`] 构造（游客时 BDUSS 为空串）。
pub async fn get_threads(
    client: &ApiClient,
    session: &Session,
    fname: &str,
    page: u32,
    page_size: u32,
    sort: ThreadSort,
    is_good: bool,
) -> Result<ThreadPage, TiebaError> {
    let req = build_request(session, fname, page, page_size, sort, is_good)?;
    let req_bytes = req.encode_to_vec();
    let res_bytes = client.proto(CMD, PATH, req_bytes).await?;

    let res = tb::FrsPageResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("FrsPageResIdl: {err}")))?;

    parse_thread_page(res)
}

/// 系统内置导航页签名称，不作为发帖可选分区。
const SYSTEM_TAB_NAMES: &[&str] = &[
    "全部",
    "热门",
    "最新",
    "视频",
    "吧主推荐",
    "吧友互助",
    "合辑",
    "精华",
    "吧友好物",
];

/// 从 `FrsPageResIdl::DataRes::nav_tab_info` 提取可供发帖选择的吧内分区列表。
fn extract_forum_tabs(data: &tb::frs_page_res_idl::DataRes) -> Vec<ThreadTab> {
    let mut tabs = Vec::new();
    let Some(nav) = data.nav_tab_info.as_ref() else {
        return tabs;
    };
    for tab in &nav.tab {
        let name = tab.tab_name.trim();
        if tab.tab_id <= 0 || name.is_empty() || SYSTEM_TAB_NAMES.contains(&name) {
            continue;
        }
        let tab_id = i64::from(tab.tab_id);
        if tabs
            .iter()
            .any(|existing: &ThreadTab| existing.tab_id == tab_id)
        {
            continue;
        }
        tabs.push(ThreadTab {
            tab_name: name.to_owned(),
            tab_id,
        });
    }
    tabs
}

/// 获取指定贴吧发帖可选的吧内分区列表。
pub async fn get_forum_tabs(
    client: &ApiClient,
    session: &Session,
    fname: &str,
) -> Result<Vec<ThreadTab>, TiebaError> {
    if fname.trim().is_empty() {
        return Err(TiebaError::InvalidInput("吧名不能为空".to_owned()));
    }
    let req = build_request(session, fname.trim(), 1, 1, ThreadSort::Reply, false)?;
    let res_bytes = client.proto(CMD, PATH, req.encode_to_vec()).await?;
    let res = tb::FrsPageResIdl::decode(&res_bytes[..])
        .map_err(|err| TiebaError::Decode(format!("FrsPageResIdl: {err}")))?;
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("FrsPageResIdl 缺少 data".to_owned()))?;
    Ok(extract_forum_tabs(&data))
}

/// 构造请求消息并校验参数。
fn build_request(
    session: &Session,
    fname: &str,
    page: u32,
    page_size: u32,
    sort: ThreadSort,
    is_good: bool,
) -> Result<tb::FrsPageReqIdl, TiebaError> {
    if !PAGE_SIZE_RANGE.contains(&page_size) {
        return Err(TiebaError::InvalidInput(format!(
            "page_size 必须在 {PAGE_SIZE_RANGE:?} 内: {page_size}"
        )));
    }
    let page = to_i32(page, "page")?;
    if page < 1 {
        return Err(TiebaError::InvalidInput(format!(
            "page 必须从 1 起: {page}"
        )));
    }

    Ok(tb::FrsPageReqIdl {
        data: Some(tb::frs_page_req_idl::DataReq {
            kw: fname.to_owned(),
            rn: page_size as i32,
            rn_need: page_size as i32 + 5,
            is_good: i32::from(is_good),
            pn: if page == 1 { 0 } else { page },
            sort_type: sort as i32,
            // 注意：proto 字段名 `_client_type` / `_client_version` 经 prost 生成后
            // 去掉了前导下划线（wire 字段号不受影响）。
            // get_threads 必须用旧版本号，否则部分吧返回 KV 灰度格式。
            common: Some(session.common_req(LEGACY_VERSION)),
            ..tb::frs_page_req_idl::DataReq::default()
        }),
    })
}

fn to_i32(value: u32, what: &str) -> Result<i32, TiebaError> {
    i32::try_from(value).map_err(|_| TiebaError::InvalidInput(format!("{what} 超出范围: {value}")))
}

/// 把响应消息归一化为 DTO。
fn parse_thread_page(res: tb::FrsPageResIdl) -> Result<ThreadPage, TiebaError> {
    if let Some(error) = &res.error {
        error.ensure_ok()?;
    }
    let data = res
        .data
        .ok_or_else(|| TiebaError::Decode("FrsPageResIdl 缺少 data".to_owned()))?;
    let forum = data.forum.unwrap_or_default();
    let pb_page = data.page.unwrap_or_default();

    // 响应里 thread 内嵌的 author 通常只剩 id，完整用户信息在 user_list 中，按 user.id 建索引
    // （与 aiotieba 的解析方式一致）。
    let users: HashMap<i64, &tb::User> =
        data.user_list.iter().map(|user| (user.id, user)).collect();

    let threads: Vec<ThreadBrief> = data
        .thread_list
        .iter()
        .map(|thread| {
            // user_list 里找不到作者时退回 thread 内嵌的 author
            let embedded = thread.author.as_ref().filter(|a| a.id == thread.author_id);
            let listed = users.get(&thread.author_id).copied().or(embedded);
            let author_name = listed
                .map(display_name)
                .or_else(|| embedded.map(display_name))
                .unwrap_or_default();
            ThreadBrief {
                id: thread.id,
                title: thread_title(thread),
                reply_num: thread.reply_num,
                view_num: thread.view_num,
                agree: thread.agree.as_ref().map_or(0, |agree| agree.agree_num),
                is_good: thread.is_good != 0,
                is_top: thread.is_top != 0,
                create_time: i64::from(thread.create_time),
                last_time: i64::from(thread.last_time_int),
                author_id: thread.author_id,
                author_name,
                author_portrait: listed.map_or_else(String::new, |user| user.portrait.clone()),
                summary: summary_of(thread),
                thumbnails: thumbnails_of(thread),
                origin_thumbnails: origin_thumbnails_of(thread),
            }
        })
        .collect();

    let current_page = pb_page.current_page.max(1) as u32;
    Ok(ThreadPage {
        forum: ForumInfo {
            id: forum.id,
            name: forum.name,
        },
        page: PageInfo {
            // 服务端对第 1 页（pn=0）会把 current_page 返回为 0，这里归一为 1。
            current_page,
            total_count: pb_page.total_count.max(0) as u32,
            total_page: pb_page.total_page.max(0) as u32,
            has_more: pb_page.has_more != 0,
            has_prev: pb_page.has_prev != 0,
        },
        threads,
    })
}

/// 用户展示名：昵称优先，没有昵称时用用户名。
fn display_name(user: &tb::User) -> String {
    if !user.name_show.is_empty() {
        user.name_show.clone()
    } else {
        user.name.clone()
    }
}

/// 帖子标题：proto 的 title 为空（视频/图片流等）时，以首楼文本兜底。
fn thread_title(thread: &tb::ThreadInfo) -> String {
    if !thread.title.is_empty() {
        return thread.title.clone();
    }
    thread
        .first_post_content
        .iter()
        .map(|content| content.text.as_str())
        .collect::<Vec<_>>()
        .join("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::CLIENT_TYPE_ANDROID;

    const KW: &str = "csgo";

    fn guest() -> Session {
        Session::default()
    }

    fn common(req: &tb::FrsPageReqIdl) -> &tb::CommonReq {
        req.data
            .as_ref()
            .and_then(|d| d.common.as_ref())
            .expect("应有 common")
    }

    fn data(req: &tb::FrsPageReqIdl) -> &tb::frs_page_req_idl::DataReq {
        req.data.as_ref().expect("应有 data")
    }

    #[test]
    fn 第1页的pn传0其余页传页码() {
        assert_eq!(
            data(&build_request(&guest(), KW, 1, 30, ThreadSort::Reply, false).unwrap()).pn,
            0
        );
        assert_eq!(
            data(&build_request(&guest(), KW, 3, 30, ThreadSort::Reply, false).unwrap()).pn,
            3
        );
    }

    #[test]
    fn 请求字段与协议一致() {
        let req = build_request(&guest(), KW, 2, 30, ThreadSort::Hot, true).unwrap();
        let d = data(&req);
        assert_eq!(d.kw, KW);
        assert_eq!(d.rn, 30);
        assert_eq!(d.rn_need, 35);
        assert_eq!(d.is_good, 1);
        assert_eq!(d.sort_type, 3);
        // 必须用旧版本号，否则部分吧会返回 KV 灰度格式
        assert_eq!(common(&req).client_version, LEGACY_VERSION);
        assert_eq!(common(&req).client_type, CLIENT_TYPE_ANDROID);
        // 游客请求不带 BDUSS
        assert!(common(&req).bduss.is_empty());
        // 登录会话的 BDUSS 经 common_req 进入请求
        let logged = Session {
            creds: Some(crate::session::test_support::fake_creds()),
            ..Session::default()
        };
        assert_eq!(
            common(&build_request(&logged, KW, 1, 30, ThreadSort::Reply, false).unwrap()).bduss,
            "FAKE_BDUSS_FOR_TEST"
        );
        assert_eq!(
            data(&build_request(&guest(), KW, 1, 30, ThreadSort::Create, false).unwrap()).sort_type,
            1
        );
        assert_eq!(
            data(&build_request(&guest(), KW, 1, 30, ThreadSort::Reply, false).unwrap()).sort_type,
            6
        );
    }

    #[test]
    fn 页码与条数越界被拒绝() {
        for bad_size in [0, 101, u32::MAX] {
            assert!(matches!(
                build_request(&guest(), KW, 1, bad_size, ThreadSort::Reply, false),
                Err(TiebaError::InvalidInput(_))
            ));
        }
        for bad_page in [0, u32::MAX] {
            assert!(matches!(
                build_request(&guest(), KW, bad_page, 30, ThreadSort::Reply, false),
                Err(TiebaError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn 排序的序列化名稳定() {
        assert_eq!(
            serde_json::to_string(&ThreadSort::Reply).unwrap(),
            "\"reply\""
        );
        assert_eq!(
            serde_json::to_string(&ThreadSort::Create).unwrap(),
            "\"create\""
        );
        assert_eq!(serde_json::to_string(&ThreadSort::Hot).unwrap(), "\"hot\"");
        assert_eq!(
            serde_json::from_str::<ThreadSort>("\"hot\"").unwrap(),
            ThreadSort::Hot
        );
    }

    fn user(id: i64, name: &str, name_show: &str) -> tb::User {
        tb::User {
            id,
            name: name.to_owned(),
            name_show: name_show.to_owned(),
            ..tb::User::default()
        }
    }

    fn thread(id: i64, title: &str, author_id: i64, first_post: &str) -> tb::ThreadInfo {
        tb::ThreadInfo {
            id,
            title: title.to_owned(),
            author_id,
            reply_num: 7,
            view_num: 99,
            is_top: 1,
            create_time: 1700000000,
            last_time_int: 1700000100,
            first_post_content: vec![tb::PbContent {
                text: first_post.to_owned(),
                ..tb::PbContent::default()
            }],
            ..tb::ThreadInfo::default()
        }
    }

    fn res_with(data: Option<tb::frs_page_res_idl::DataRes>) -> tb::FrsPageResIdl {
        tb::FrsPageResIdl { error: None, data }
    }

    fn data_res(
        threads: Vec<tb::ThreadInfo>,
        users: Vec<tb::User>,
    ) -> tb::frs_page_res_idl::DataRes {
        tb::frs_page_res_idl::DataRes {
            forum: Some(tb::frs_page_res_idl::data_res::ForumInfo {
                id: 3056531,
                name: KW.to_owned(),
                ..Default::default()
            }),
            page: Some(tb::Page {
                current_page: 0,
                total_count: 5,
                total_page: 1,
                has_more: 1,
                has_prev: 0,
                ..Default::default()
            }),
            thread_list: threads,
            user_list: users,
            ..Default::default()
        }
    }

    #[test]
    fn errorno非0是业务错误() {
        let res = tb::FrsPageResIdl {
            error: Some(tb::Error {
                errorno: 4,
                errmsg: "吧不存在".to_owned(),
            }),
            data: None,
        };
        match parse_thread_page(res) {
            Err(TiebaError::Api { code: 4, message }) => assert_eq!(message, "吧不存在"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }

    #[test]
    fn 成功响应缺少data是响应异常() {
        assert!(matches!(
            parse_thread_page(res_with(None)),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 作者从user_list解析并优先昵称() {
        let res = res_with(Some(data_res(
            vec![
                thread(1, "有作者", 7, "x"),
                thread(2, "", 8, "首楼文本兜底"),
            ],
            vec![user(7, "旧用户名", "昵称")],
        )));
        let page = parse_thread_page(res).unwrap();
        assert_eq!(page.forum.id, 3056531);
        assert_eq!(page.forum.name, KW);
        let [first, second] = <[ThreadBrief; 2]>::try_from(page.threads).unwrap();
        assert_eq!(first.author_id, 7);
        assert_eq!(first.author_name, "昵称");
        // user_list 里没有的作者名字留空，标题为空时取首楼文本
        assert_eq!(second.author_name, "");
        assert_eq!(second.title, "首楼文本兜底");
        assert_eq!(second.reply_num, 7);
        assert!(second.is_top);
    }

    #[test]
    fn 没有昵称时用用户名() {
        assert_eq!(display_name(&user(1, "用户名", "")), "用户名");
        assert_eq!(display_name(&user(1, "用户名", "昵称")), "昵称");
    }

    #[test]
    fn 分页字段归一() {
        let res = res_with(Some(data_res(vec![], vec![])));
        let page = parse_thread_page(res).unwrap();
        // 第 1 页服务端返回 current_page=0，归一为 1
        assert_eq!(page.page.current_page, 1);
        assert_eq!(page.page.total_count, 5);
        assert_eq!(page.page.total_page, 1);
        assert!(page.page.has_more);
        assert!(!page.page.has_prev);
        assert!(page.threads.is_empty());
    }

    #[test]
    fn 提取吧内发帖分区并过滤系统标签与无效id() {
        let mut data = data_res(vec![], vec![]);
        data.nav_tab_info = Some(tb::frs_page_res_idl::data_res::NavTabInfo {
            tab: vec![
                tb::FrsTabInfo {
                    tab_id: 0,
                    tab_name: "全部".to_owned(),
                    tab_code: String::new(),
                },
                tb::FrsTabInfo {
                    tab_id: 1,
                    tab_name: "热门".to_owned(),
                    tab_code: String::new(),
                },
                tb::FrsTabInfo {
                    tab_id: 101,
                    tab_name: " 讨论交流 ".to_owned(),
                    tab_code: String::new(),
                },
                tb::FrsTabInfo {
                    tab_id: 101,
                    tab_name: "重复ID".to_owned(),
                    tab_code: String::new(),
                },
                tb::FrsTabInfo {
                    tab_id: 102,
                    tab_name: "".to_owned(),
                    tab_code: String::new(),
                },
                tb::FrsTabInfo {
                    tab_id: 103,
                    tab_name: "交易求助".to_owned(),
                    tab_code: String::new(),
                },
            ],
        });

        let tabs = extract_forum_tabs(&data);
        assert_eq!(
            tabs,
            vec![
                ThreadTab {
                    tab_name: "讨论交流".to_owned(),
                    tab_id: 101,
                },
                ThreadTab {
                    tab_name: "交易求助".to_owned(),
                    tab_id: 103,
                },
            ]
        );
    }
}
