//! 帖子阅读链路探针：真实调用 get_posts / get_comments，只读。
//!
//! 用法（cargo run --example probe_thread_detail -- <子命令>）：
//! - `smoke [吧名]`  默认子命令：threads 拿第一页第一个非置顶帖 → get_posts →
//!   挑一个 reply_num > 0 的楼层调 get_comments
//! - `posts <tid> [页码]`      直接拉帖子详情（只打印前 5 楼）
//! - `comments <tid> <pid> [页码]`  直接拉楼中楼
//! - `find <tid> <pid>`        在帖子里定位一个 pid 是楼层还是楼中楼
//!   （逐页扫楼层与楼中楼，用来核对消息类接口给的「对象类型」；大帖请求较多）
//!
//! 默认游客态；设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录、以登录态运行。

use unitieba_lib::api::thread_detail::comments::{CommentSort, get_comments};
use unitieba_lib::api::thread_detail::content::ContentFragment;
use unitieba_lib::api::thread_detail::posts::{PostSort, get_posts};
use unitieba_lib::api::threads::{ThreadSort, get_threads};
use unitieba_lib::http::ApiClient;
use unitieba_lib::probe_support;
use unitieba_lib::session::Session;

fn usage() -> ! {
    eprintln!(
        "用法: probe_thread_detail [smoke [吧名]] | posts <tid> [页码] | comments <tid> <pid> [页码] | \
         find <tid> <pid>"
    );
    std::process::exit(2);
}

/// 碎片的简短展示文本。
fn frag_summary(fragment: &ContentFragment) -> String {
    match fragment {
        ContentFragment::Text { text } => format!("text({text:?})"),
        ContentFragment::Emoji { id, desc } => format!("emoji[{id}]({desc})"),
        ContentFragment::Image {
            url720,
            url960,
            url_origin,
            show_width,
            show_height,
            hash,
            ..
        } => format!(
            "image({show_width}x{show_height} hash={hash} 720={} 960={} origin={})",
            short(url720),
            short(url960),
            short(url_origin)
        ),
        ContentFragment::At { text, user_id, .. } => format!("at({text}, uid={user_id})"),
        ContentFragment::Link {
            url, is_external, ..
        } => {
            if *is_external {
                format!("link→{}", short(url))
            } else {
                format!("link({})", short(url))
            }
        }
        ContentFragment::Video { src, duration, .. } => {
            format!("video({}s, {})", duration, short(src))
        }
        ContentFragment::Voice { md5, duration } => {
            format!("voice({duration}s md5={})", short(md5))
        }
        ContentFragment::TiebaPlus { text, .. } => format!("tiebaPlus({text})"),
    }
}

/// URL 太长时截短。
fn short(url: &str) -> String {
    if url.chars().count() <= 60 {
        url.to_owned()
    } else {
        format!("{}…", url.chars().take(60).collect::<String>())
    }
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
    let session = probe_support::session_from_env(&client).await;
    let first = args.first().map(String::as_str);

    match first {
        Some("posts") => {
            let Some(tid) = args.get(1).and_then(|s| s.parse::<i64>().ok()) else {
                usage()
            };
            let page: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            run_posts(&client, &session, tid, page).await;
        }
        Some("comments") => {
            let (Ok(tid), Ok(pid)) = (
                args.get(1).and_then(|s| s.parse::<i64>().ok()).ok_or(()),
                args.get(2).and_then(|s| s.parse::<i64>().ok()).ok_or(()),
            ) else {
                usage()
            };
            let page: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            run_comments(&client, &session, tid, pid, page).await;
        }
        Some("find") => {
            let (Ok(tid), Ok(pid)) = (
                args.get(1).and_then(|s| s.parse::<i64>().ok()).ok_or(()),
                args.get(2).and_then(|s| s.parse::<i64>().ok()).ok_or(()),
            ) else {
                usage()
            };
            run_find(&client, &session, tid, pid).await;
        }
        _ => {
            // `smoke [吧名]` 或默认冒烟；显式写了 "smoke" 时吧名取第 2 个参数
            let fname = match first {
                Some("smoke") => args.get(1).cloned(),
                _ => args.first().cloned(),
            }
            .unwrap_or_else(|| "csgo".to_owned());
            run_smoke(&client, &session, &fname).await;
        }
    }
}

/// 冒烟：threads → get_posts → get_comments。
async fn run_smoke(client: &ApiClient, session: &Session, fname: &str) {
    println!("== smoke: 吧「{fname}」第 1 页 ==");
    let thread_page =
        match get_threads(client, session, fname, 1, 20, ThreadSort::Reply, false).await {
            Ok(page) => page,
            Err(err) => {
                eprintln!("get_threads 失败: {err}");
                std::process::exit(1);
            }
        };

    // 第一个非置顶帖；若它整页楼层都没有楼中楼，向后多试几帖，保证冒烟到 get_comments
    let candidates: Vec<_> = thread_page
        .threads
        .iter()
        .filter(|thread| !thread.is_top)
        .take(4)
        .collect();
    let Some(target) = candidates.first() else {
        eprintln!("第一页没有非置顶帖");
        std::process::exit(1);
    };
    println!(
        "选中帖子 tid={} 「{}」 回复={} 赞={} 作者={}",
        target.id, target.title, target.reply_num, target.agree, target.author_name
    );

    let mut posts_detail: Option<unitieba_lib::api::thread_detail::posts::ThreadDetail> = None;
    for candidate in &candidates {
        let detail = match get_posts(
            client,
            session,
            candidate.id,
            1,
            30,
            PostSort::Asc,
            false,
            true,
            None,
        )
        .await
        {
            Ok(detail) => detail,
            Err(err) => {
                eprintln!("get_posts 失败 (tid={}): {err}", candidate.id);
                std::process::exit(1);
            }
        };
        let has_comment_floor = detail.posts.iter().any(|post| post.reply_num > 0);
        if posts_detail.is_none() {
            print_posts(&detail);
            posts_detail = Some(detail.clone());
        }
        if has_comment_floor {
            posts_detail = Some(detail);
            break;
        }
        println!(
            "（tid={} 的本页楼层没有楼中楼，换下一帖试试）",
            candidate.id
        );
    }
    let Some(detail) = posts_detail else {
        return;
    };

    // 找一个 reply_num > 0 的楼层调楼中楼
    let Some(floor) = detail.posts.iter().find(|post| post.reply_num > 0) else {
        println!("（试过的帖子都没有 reply_num > 0 的楼层，跳过楼中楼）");
        return;
    };
    println!(
        "\n== 楼中楼: 帖 tid={} 楼层 pid={} floor={} reply_num={} ==",
        detail.thread.id, floor.id, floor.floor, floor.reply_num
    );
    run_comments(client, session, detail.thread.id, floor.id, 1).await;
}

/// 拉一页帖子详情并打印。
async fn run_posts(client: &ApiClient, session: &Session, tid: i64, page: u32) {
    match get_posts(
        client,
        session,
        tid,
        page,
        30,
        PostSort::Asc,
        false,
        true,
        None,
    )
    .await
    {
        Ok(detail) => print_posts(&detail),
        Err(err) => {
            eprintln!("get_posts 失败: {err}");
            std::process::exit(1);
        }
    }
}

fn print_posts(detail: &unitieba_lib::api::thread_detail::posts::ThreadDetail) {
    let thread = &detail.thread;
    println!(
        "标题: {} (tid={})\n吧: {} (fid={})\n作者: {} (uid={}) ip={}\n浏览={} 回复={} 分享={} 赞={} 踩={} 收藏={} 创建={}s 分享帖={}",
        thread.title,
        thread.id,
        detail.forum.name,
        detail.forum.id,
        thread.author.show_name(),
        thread.author_id,
        thread.author.ip_address,
        thread.view_num,
        thread.reply_num,
        thread.share_num,
        thread.agree,
        thread.disagree,
        thread.collect_num,
        thread.create_time,
        thread.is_share,
    );
    println!("首楼碎片 {} 条，前 5 条:", thread.contents.len());
    for fragment in thread.contents.iter().take(5) {
        println!("  - {}", frag_summary(fragment));
    }
    println!(
        "页: {}/{} 页 has_more={} 本页 {} 楼",
        detail.page.current_page,
        detail.page.total_page,
        detail.page.has_more,
        detail.posts.len()
    );
    for post in detail.posts.iter().take(5) {
        println!(
            "\n{}楼 pid={} 作者={}(uid={}) 赞={} 楼中楼数={} 时间={}s 楼主={} ip={}",
            post.floor,
            post.id,
            post.author.show_name(),
            post.author_id,
            post.agree,
            post.reply_num,
            post.create_time,
            post.is_thread_author,
            post.author.ip_address,
        );
        println!("  正文: {}", short(&post.text));
        for fragment in post.contents.iter().take(6) {
            println!("  - {}", frag_summary(fragment));
        }
        for comment in post.comments.iter().take(3) {
            println!(
                "  ↳ 楼中楼 pid={} {}{}: {}",
                comment.id,
                if comment.reply_to_user_id != 0 {
                    format!("(回复 uid={}) ", comment.reply_to_user_id)
                } else {
                    String::new()
                },
                comment.author.show_name(),
                short(&comment.text),
            );
        }
    }
}

/// 拉一页楼中楼并打印。
async fn run_comments(client: &ApiClient, session: &Session, tid: i64, pid: i64, page: u32) {
    match get_comments(client, session, tid, pid, page, false, CommentSort::Asc).await {
        Ok(result) => {
            println!(
                "帖: 「{}」 楼层 {}楼 pid={} 页 {}/{} has_more={}",
                short(&result.thread.title),
                result.floor.floor,
                result.floor.id,
                result.page.current_page,
                result.page.total_page,
                result.page.has_more,
            );
            for comment in &result.comments {
                println!(
                    "  pid={} {}(uid={}){}: {} 赞={} 时间={}s 碎片 {} 条",
                    comment.id,
                    comment.author.show_name(),
                    comment.author_id,
                    if comment.reply_to_user_id != 0 {
                        format!("(回复 uid={})", comment.reply_to_user_id)
                    } else {
                        String::new()
                    },
                    short(&comment.text),
                    comment.agree,
                    comment.create_time,
                    comment.contents.len(),
                );
                for fragment in comment.contents.iter().take(3) {
                    println!("    - {}", frag_summary(fragment));
                }
            }
        }
        Err(err) => {
            eprintln!("get_comments 失败: {err}");
            std::process::exit(1);
        }
    }
}

/// 在帖子里定位一个 pid：是楼层，还是某个楼层下的楼中楼。
async fn run_find(client: &ApiClient, session: &Session, tid: i64, pid: i64) {
    let mut scanned_floors = 0usize;
    for page in 1..=100u32 {
        let detail = match get_posts(
            client,
            session,
            tid,
            page,
            30,
            PostSort::Asc,
            false,
            true,
            None,
        )
        .await
        {
            Ok(detail) => detail,
            Err(err) => {
                eprintln!("get_posts 第 {page} 页失败: {err}");
                std::process::exit(1);
            }
        };
        if let Some(post) = detail.posts.iter().find(|post| post.id == pid) {
            println!(
                "pid {pid} 是楼层：第 {page} 页 {} 楼，楼中楼数 {}",
                post.floor, post.reply_num
            );
            return;
        }
        scanned_floors += detail.posts.len();
        for post in detail.posts.iter().filter(|post| post.reply_num > 0) {
            for comment_page in 1..=100u32 {
                let result = match get_comments(
                    client,
                    session,
                    tid,
                    post.id,
                    comment_page,
                    false,
                    CommentSort::Asc,
                )
                .await
                {
                    Ok(result) => result,
                    Err(err) => {
                        eprintln!(
                            "get_comments（楼层 {}）第 {comment_page} 页失败: {err}",
                            post.id
                        );
                        break;
                    }
                };
                if result.comments.iter().any(|comment| comment.id == pid) {
                    println!(
                        "pid {pid} 是楼中楼：父楼层 pid={}（{} 楼），楼中楼第 {comment_page} 页",
                        post.id, post.floor
                    );
                    return;
                }
                if !result.page.has_more {
                    break;
                }
            }
        }
        if !detail.page.has_more {
            break;
        }
    }
    println!(
        "pid {pid} 不在 tid {tid} 的 {scanned_floors} 个楼层及其楼中楼里\
         （可能已删除，或不在当前账号的可见范围）"
    );
}
