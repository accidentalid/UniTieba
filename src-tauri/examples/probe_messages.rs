//! 消息中心与用户资料接口冒烟探针：真实调用，默认游客态、只读。
//!
//! 用法：
//! - `probe_messages agrees [lastAgreeId] [rn]`  收到的赞（登录态；游客多为空页/未登录错误）
//! - `probe_messages ats [页]`                   @ 我的（同上）
//! - `probe_messages replys [页]`                回复我的（同上）
//! - `probe_messages profile <uid>`              用户主页资料（游客可查公开用户）
//! - `probe_messages follows <uid> [页]`         关注列表（游客可查公开用户）
//! - `probe_messages fans <uid> [页]`            粉丝列表（游客可查公开用户）
//!
//! 另两个移植的接口不设子命令：`push_notify`（cmd=202006）与 `set_msg_readed`
//! （cmd=205006）在参考库（aiotieba）里走 WebSocket 通道，本项目还没有 WS
//! 基础设施，只移植了编解码纯函数（见 `api::messages::notify`，由离线单测覆盖），
//! 没有可真实调用的 HTTP 入口；标记已读是写操作，也不实测。
//!
//! 默认游客态；设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录、以登录态运行。
//! 游客本来就没有凭据，输出只含公开数据。

use unitieba_lib::api::discovery::user::{get_fans, get_followed_users, get_user_profile};
use unitieba_lib::api::messages::agrees::DEFAULT_PAGE_SIZE;
use unitieba_lib::api::messages::agrees::get_agrees;
use unitieba_lib::api::messages::ats::get_ats;
use unitieba_lib::api::messages::replys::get_replys;
use unitieba_lib::http::ApiClient;
use unitieba_lib::probe_support;
use unitieba_lib::session::Session;

fn usage() -> ! {
    eprintln!(
        "用法: probe_messages agrees [lastAgreeId] [rn] | ats [页] | replys [页] | \
         profile <uid> | follows <uid> [页] | fans <uid> [页]"
    );
    std::process::exit(2);
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let client = match ApiClient::new() {
        Ok(client) => client,
        Err(err) => {
            eprintln!("创建客户端失败: {err}");
            std::process::exit(1);
        }
    };
    // 默认游客态；仅在显式设置 UNITIEBA_BDUSS_FILE 时以登录态运行
    let session = probe_support::session_from_env(&client).await;

    let Some(cmd) = args.first().cloned() else {
        usage()
    };
    let rest = &args[1..];
    let result = match cmd.as_str() {
        "agrees" => {
            agrees_probe(
                &client,
                &session,
                rest.first().and_then(|s| s.parse().ok()).unwrap_or(0),
                rest.get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(DEFAULT_PAGE_SIZE),
            )
            .await
        }
        "ats" => ats_probe(&client, &session, page_of(rest, 0)).await,
        "replys" => replys_probe(&client, &session, page_of(rest, 0)).await,
        "profile" => profile_probe(&client, &session, parse_uid(arg_or_usage(rest, 0))).await,
        "follows" => {
            follows_probe(
                &client,
                &session,
                parse_uid(arg_or_usage(rest, 0)),
                page_of(rest, 1),
            )
            .await
        }
        "fans" => {
            fans_probe(
                &client,
                &session,
                parse_uid(arg_or_usage(rest, 0)),
                page_of(rest, 1),
            )
            .await
        }
        _ => usage(),
    };

    if let Err(err) = result {
        eprintln!("失败: {err}");
        std::process::exit(1);
    }
}

fn arg_or_usage(args: &[String], index: usize) -> String {
    match args.get(index) {
        Some(value) => value.clone(),
        None => usage(),
    }
}

/// 可选的页码参数（`index` 为它在参数里的位置），缺省为第 1 页。
fn page_of(args: &[String], index: usize) -> u32 {
    args.get(index).and_then(|s| s.parse().ok()).unwrap_or(1)
}

fn parse_uid(raw: String) -> i64 {
    raw.parse().unwrap_or_else(|_| {
        eprintln!("uid 必须是数字: {raw}");
        std::process::exit(2);
    })
}

fn clip(text: &str, limit: usize) -> String {
    let text = text.replace('\n', " ");
    if text.chars().count() > limit {
        format!("{}…", text.chars().take(limit).collect::<String>())
    } else {
        text
    }
}

async fn agrees_probe(
    client: &ApiClient,
    session: &Session,
    last_agree_id: i64,
    rn: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let page = get_agrees(client, session, last_agree_id, rn).await?;
    println!(
        "收到的赞：{} 条（游标 last_agree_id={last_agree_id}，has_more={}）",
        page.items.len(),
        page.has_more
    );
    for (i, item) in page.items.iter().take(20).enumerate() {
        // kind 原值：1 楼层 / 2 楼中楼 / 3 主题帖
        println!(
            "{}. uid={} 赞了 [{}吧 tid={}] kind={} 楼层pid={} 时间={}s{}",
            i + 1,
            item.user.id,
            item.thread.forum_name,
            item.thread.thread_id,
            item.kind,
            item.post.as_ref().map_or(0, |post| post.post_id),
            item.create_time,
            if item.is_del { " [已删除]" } else { "" },
        );
        if let Some(post) = &item.post {
            println!("   被赞内容: {}", clip(&post.text, 40));
        }
    }
    Ok(())
}

async fn ats_probe(
    client: &ApiClient,
    session: &Session,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_ats(client, session, page).await?;
    println!(
        "@ 我的：第 {} 页 {} 条（has_more={} has_prev={}）",
        result.current_page,
        result.items.len(),
        result.has_more,
        result.has_prev
    );
    for (i, item) in result.items.iter().take(20).enumerate() {
        // kind 是 aiotieba ContentType 原值：1 主题帖 / 2 楼层 / 3 楼中楼
        println!(
            "{}. uid={} 在 [{}吧 tid={}] @ 了你，pid={} kind={} 父楼层={} 时间={}s",
            i + 1,
            item.user.id,
            item.thread.forum_name,
            item.thread.thread_id,
            item.post_id,
            item.kind,
            item.quote_post.as_ref().map_or(0, |post| post.post_id),
            item.create_time,
        );
        println!(
            "   标题: {} ｜ 预览: {}",
            clip(&item.thread.title, 24),
            clip(&item.text, 40)
        );
    }
    Ok(())
}

async fn replys_probe(
    client: &ApiClient,
    session: &Session,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_replys(client, session, page).await?;
    println!(
        "回复我的：第 {} 页 {} 条（has_more={} has_prev={}）",
        result.current_page,
        result.items.len(),
        result.has_more,
        result.has_prev
    );
    for (i, item) in result.items.iter().take(20).enumerate() {
        println!(
            "{}. {}（{}） 回复了 [{}吧 tid={}] pid={} {} 时间={}s",
            i + 1,
            if item.user.nick_name.is_empty() {
                &item.user.name
            } else {
                &item.user.nick_name
            },
            item.user.id,
            item.forum_name,
            item.thread_id,
            item.post_id,
            if item.is_floor { "（楼中楼）" } else { "" },
            item.create_time,
        );
        println!("   回复内容: {}", clip(&item.text, 60));
    }
    Ok(())
}

async fn profile_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let home = get_user_profile(client, session, uid).await?;
    println!(
        "用户 {}: {} ({})  性别={} 等级={}({}) ip={}",
        home.id,
        if home.nick_name.is_empty() {
            &home.name
        } else {
            &home.nick_name
        },
        home.name,
        home.sex,
        home.level_id,
        if home.level_name.is_empty() {
            "-"
        } else {
            &home.level_name
        },
        if home.ip_location.is_empty() {
            "-"
        } else {
            &home.ip_location
        },
    );
    println!(
        "粉丝={} 关注={} 获赞={} 帖子={} 回复={} 吧数={} 吧龄={}",
        home.fan_count,
        home.follow_count,
        home.agree_count,
        home.thread_count,
        home.post_count,
        home.forum_count,
        if home.tb_age.is_empty() {
            "-"
        } else {
            &home.tb_age
        },
    );
    if !home.intro.is_empty() {
        println!("简介: {}", home.intro);
    }
    if !home.bazhu_title.is_empty() {
        println!("吧主头衔: {}", home.bazhu_title);
    }
    if !home.god_field.is_empty() {
        println!("大神领域: {}", home.god_field);
    }
    println!("portrait 长度: {}", home.portrait.len());
    println!("最近发帖 {} 条:", home.recent_posts.len());
    for (i, item) in home.recent_posts.iter().take(10).enumerate() {
        println!(
            "{}. [{}吧 tid={}] {}  回复={} {}",
            i + 1,
            item.forum_name,
            item.thread_id,
            if item.title.is_empty() {
                "(无标题)"
            } else {
                &item.title
            },
            item.reply_num,
            clip(&item.text, 40),
        );
    }
    Ok(())
}

async fn follows_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_followed_users(client, session, uid, page).await?;
    println!(
        "用户 {uid} 关注的人（第 {page} 页，{} 条，has_more={}）：",
        result.items.len(),
        result.has_more
    );
    print_listed_users(&result.items);
    Ok(())
}

async fn fans_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_fans(client, session, uid, page).await?;
    println!(
        "用户 {uid} 的粉丝（第 {page} 页，{} 条，has_more={}）：",
        result.items.len(),
        result.has_more
    );
    print_listed_users(&result.items);
    Ok(())
}

fn print_listed_users(items: &[unitieba_lib::api::discovery::user::ListedUser]) {
    for (i, user) in items.iter().take(20).enumerate() {
        println!(
            "{}. {}（{}）{}{}",
            i + 1,
            if user.nick_name.is_empty() {
                &user.name
            } else {
                &user.nick_name
            },
            user.id,
            if user.followed { " [已关注]" } else { "" },
            if user.intro.is_empty() {
                String::new()
            } else {
                format!("  {}", clip(&user.intro, 30))
            },
        );
    }
}
