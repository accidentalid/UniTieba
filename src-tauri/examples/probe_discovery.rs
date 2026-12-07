//! 发现类接口冒烟探针：真实调用 discovery 模块各接口，游客态、只读。
//!
//! 用法：
//! - `probe_discovery fid <吧名>`            查 fid
//! - `probe_discovery user <uid>`            用户信息
//! - `probe_discovery user-posts <uid> [页]` 用户回复列表
//! - `probe_discovery user-threads <uid> [页]` 用户主题帖列表
//! - `probe_discovery forum <吧名或fid>`     吧详情
//! - `probe_discovery follow-forums [uid]`   关注的吧列表（需登录；省略 uid 用当前账号）
//! - `probe_discovery search <词> [页]`      全吧帖子搜索
//! - `probe_discovery search-forum <词>`     吧搜索
//! - `probe_discovery search-user <词>`      用户搜索
//! - `probe_discovery sug <词>`              搜索联想
//!
//! 默认游客态；设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录、以登录态运行。

use unitieba_lib::api::discovery::fid::get_fid;
use unitieba_lib::api::discovery::follow_forums::get_follow_forums;
use unitieba_lib::api::discovery::forum::{ForumRef, get_forum_detail};
use unitieba_lib::api::discovery::search::{
    SearchSort, search_forums, search_suggest, search_threads, search_users,
};
use unitieba_lib::api::discovery::user::{get_user_info, get_user_posts, get_user_threads};
use unitieba_lib::http::ApiClient;
use unitieba_lib::probe_support;
use unitieba_lib::session::Session;

fn usage() -> ! {
    eprintln!(
        "用法: probe_discovery fid <吧名> | user <uid> | user-posts <uid> [页] | user-threads <uid> [页] | \
         forum <吧名或fid> | follow-forums [uid] | search <词> [页] | search-forum <词> | \
         search-user <词> | sug <词>"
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
        "fid" => fid_probe(&client, arg_or_usage(rest, 0)).await,
        "user" => user_probe(&client, &session, parse_uid(arg_or_usage(rest, 0))).await,
        "user-posts" => {
            user_posts_probe(
                &client,
                &session,
                parse_uid(arg_or_usage(rest, 0)),
                page_of(rest, 1),
            )
            .await
        }
        "user-threads" => {
            user_threads_probe(
                &client,
                &session,
                parse_uid(arg_or_usage(rest, 0)),
                page_of(rest, 1),
            )
            .await
        }
        "forum" => forum_probe(&client, &session, arg_or_usage(rest, 0)).await,
        "follow-forums" => {
            // 省略 uid 时用当前登录账号的 uid；游客态没有 uid，会得到参数错误
            let uid = rest
                .first()
                .map(|s| s.parse().unwrap_or(0))
                .or_else(|| session.user.as_ref().map(|user| user.uid));
            follow_forums_probe(&client, &session, uid).await
        }
        "search" => search_probe(&client, &session, arg_or_usage(rest, 0), page_of(rest, 1)).await,
        "search-forum" => search_forum_probe(&client, &session, arg_or_usage(rest, 0)).await,
        "search-user" => search_user_probe(&client, &session, arg_or_usage(rest, 0)).await,
        "sug" => sug_probe(&client, &session, arg_or_usage(rest, 0)).await,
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

fn page_of(args: &[String], default: u32) -> u32 {
    args.get(1).and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn parse_uid(raw: String) -> i64 {
    raw.parse().unwrap_or_else(|_| {
        eprintln!("uid 必须是数字: {raw}");
        std::process::exit(2);
    })
}

async fn fid_probe(
    client: &ApiClient,
    fname: String,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let fid = get_fid(client, &fname).await?;
    println!("吧名: {fname}  fid: {fid}");
    Ok(())
}

async fn user_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let profile = get_user_info(client, session, uid).await?;
    println!(
        "用户 {}: {} ({})  性别={} 会员={}",
        profile.id, profile.nick_name, profile.name, profile.gender, profile.is_vip
    );
    println!("portrait 长度: {}", profile.portrait.len());
    Ok(())
}

async fn user_posts_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_user_posts(client, session, uid, page, 20).await?;
    print_user_contents("回复", &result);
    Ok(())
}

async fn user_threads_probe(
    client: &ApiClient,
    session: &Session,
    uid: i64,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = get_user_threads(client, session, uid, page).await?;
    print_user_contents("主题帖", &result);
    Ok(())
}

fn print_user_contents(kind: &str, result: &unitieba_lib::api::discovery::user::UserContentPage) {
    if let Some(author) = &result.author {
        println!(
            "作者 {}: {} ({})  portrait 长度 {}",
            author.id,
            author.nick_name,
            author.name,
            author.portrait.len()
        );
    }
    println!("本页 {} 条{}：", kind, result.items.len());
    for (i, item) in result.items.iter().take(10).enumerate() {
        let text = item.text.replace('\n', " ");
        let text = if text.chars().count() > 40 {
            format!("{}…", text.chars().take(40).collect::<String>())
        } else {
            text
        };
        println!(
            "{}. [{}吧 tid={}] {}  回复={} 创建={}s  {}{}",
            i + 1,
            item.forum_name,
            item.thread_id,
            if item.title.is_empty() {
                "(无标题)"
            } else {
                &item.title
            },
            item.reply_num,
            item.create_time,
            text,
            if item.is_thread { " [主题帖]" } else { "" },
        );
    }
}

async fn forum_probe(
    client: &ApiClient,
    session: &Session,
    name_or_fid: String,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let detail = get_forum_detail(client, session, ForumRef::parse(&name_or_fid)).await?;
    println!(
        "吧: {} (fid={})  分类: {}  关注: {}  发帖: {}  吧务: {}",
        detail.fname,
        detail.fid,
        if detail.category.is_empty() {
            "-"
        } else {
            &detail.category
        },
        detail.member_num,
        detail.post_num,
        detail.has_bawu
    );
    println!(
        "头像长度: 小图 {} 原图 {}  标语: {}",
        detail.avatar.len(),
        detail.origin_avatar.len(),
        if detail.slogan.is_empty() {
            "-"
        } else {
            &detail.slogan
        }
    );
    Ok(())
}

async fn follow_forums_probe(
    client: &ApiClient,
    session: &Session,
    uid: Option<i64>,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let uid = uid.unwrap_or(0);
    let result = get_follow_forums(client, session, uid, 1, 50).await?;
    println!(
        "用户 {uid} 关注的吧（第 1 页，{} 条）:",
        result.forums.len()
    );
    for (i, forum) in result.forums.iter().take(20).enumerate() {
        println!(
            "{}. {} (fid={})  等级={} 经验={}",
            i + 1,
            forum.fname,
            forum.fid,
            forum.level,
            forum.exp
        );
    }
    println!("has_more: {}", result.has_more);
    Ok(())
}

async fn search_probe(
    client: &ApiClient,
    session: &Session,
    word: String,
    page: u32,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = search_threads(client, session, &word, page, 20, SearchSort::Relevant).await?;
    println!(
        "搜索 \"{word}\" 第 {} 页：{} 条，has_more={}",
        result.current_page,
        result.items.len(),
        result.has_more
    );
    for (i, item) in result.items.iter().take(10).enumerate() {
        let text = item.content.replace('\n', " ");
        println!(
            "{}. [{}吧 tid={}] {}  回复={} 赞={} 作者={}",
            i + 1,
            item.forum_name,
            item.tid,
            item.title,
            item.reply_num,
            item.like_num,
            if item.author.nick_name.is_empty() {
                &item.author.name
            } else {
                &item.author.nick_name
            },
        );
        if !text.is_empty() {
            println!("   {}", text);
        }
    }
    Ok(())
}

async fn search_forum_probe(
    client: &ApiClient,
    session: &Session,
    word: String,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = search_forums(client, session, &word).await?;
    if let Some(exact) = &result.exact {
        println!(
            "精确: {} (fid={})  关注={} 发帖={}",
            exact.forum_name, exact.forum_id, exact.concern_num, exact.post_num
        );
    } else {
        println!("精确: 无");
    }
    println!("模糊 {} 条:", result.fuzzy.len());
    for (i, forum) in result.fuzzy.iter().take(10).enumerate() {
        println!(
            "{}. {} (fid={})  关注={}",
            i + 1,
            forum.forum_name,
            forum.forum_id,
            forum.concern_num
        );
    }
    Ok(())
}

async fn search_user_probe(
    client: &ApiClient,
    session: &Session,
    word: String,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let result = search_users(client, session, &word).await?;
    if let Some(exact) = &result.exact {
        println!(
            "精确: id={} {} ({})  粉丝={}",
            exact.id, exact.nick_name, exact.name, exact.fans_num
        );
    } else {
        println!("精确: 无");
    }
    println!("模糊 {} 条:", result.fuzzy.len());
    for (i, user) in result.fuzzy.iter().take(10).enumerate() {
        println!(
            "{}. id={} {} ({})  粉丝={}",
            i + 1,
            user.id,
            user.nick_name,
            user.name,
            user.fans_num
        );
    }
    Ok(())
}

async fn sug_probe(
    client: &ApiClient,
    session: &Session,
    word: String,
) -> Result<(), unitieba_lib::error::TiebaError> {
    let list = search_suggest(client, session, &word).await?;
    println!("联想 \"{}\"：{} 条", word, list.len());
    for (i, sug) in list.iter().take(10).enumerate() {
        println!("{}. {sug}", i + 1);
    }
    Ok(())
}
