//! 首页信息流冒烟探针：真实调用，只读、无副作用。
//!
//! 用法：
//! - `probe_feeds personalized [页码] [refresh]`  首页「推荐」（游客态返回空页，需登录态才有内容）
//! - `probe_feeds hot [tab_code]`                 首页「热门」（如 `hot all`）
//! - `probe_feeds userlike [pageTag] [lastRequestUnix]`  关注流（游客态返回空页）
//! - `probe_feeds topiclist`                      热门话题榜
//! - `probe_feeds bang thread [tab_code]`         帖子热榜（threadbang，如 `bang thread thread_uv_num`）
//! - `probe_feeds bang forum [tab_code]`          吧热榜（forumbang，如 `bang forum forum_like_num`）
//!
//! 默认游客态；设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录、以登录态运行。
//! 输出只含接口返回的公开数据，不含任何凭据。

use unitieba_lib::api::feeds::bang::{self, BangForum};
use unitieba_lib::api::feeds::hot::get_hot_threads;
use unitieba_lib::api::feeds::personalized::get_personalized;
use unitieba_lib::api::feeds::topic_list::{self, TopicItem};
use unitieba_lib::api::feeds::userlike::{UserLikeItem, get_userlike};
use unitieba_lib::api::feeds::{FeedPage, FeedThread};
use unitieba_lib::error::TiebaError;
use unitieba_lib::http::ApiClient;
use unitieba_lib::probe_support;

fn usage() -> ! {
    eprintln!(
        "用法: probe_feeds personalized [页码] [refresh] | hot [tab_code] | userlike | topiclist | bang thread|forum [tab_code]"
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
    // 默认游客态，不读任何凭据；仅在显式设置 UNITIEBA_BDUSS_FILE 时以登录态运行
    let session = probe_support::session_from_env(&client).await;

    match args.first().map(String::as_str) {
        Some("personalized") => {
            let page = args.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
            let refresh = matches!(args.get(2).map(String::as_str), Some("refresh"));
            println!("== 推荐流 personalized page={page} refresh={refresh} ==");
            print_feed_page(get_personalized(&client, &session, page, refresh).await);
        }
        Some("hot") => {
            let tab = args.get(1).map(String::as_str).unwrap_or("all");
            println!("== 热门流 hotThreadList tab_code={tab} ==");
            match get_hot_threads(&client, &session, tab).await {
                Ok(hot) => {
                    println!(
                        "分类 ({}): {}",
                        hot.tabs.len(),
                        hot.tabs
                            .iter()
                            .map(|t| format!("{}({})", t.name, t.code))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    print_feed_page(Ok(FeedPage {
                        page: hot.page,
                        items: hot.items,
                    }));
                }
                Err(err) => println!("失败: {err}"),
            }
        }
        Some("userlike") => {
            let page_tag = args.get(1).cloned().unwrap_or_default();
            let last_request_unix = args.get(2).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            println!(
                "== 关注流 userlike（page_tag={page_tag:?} last_request_unix={last_request_unix}） =="
            );
            match get_userlike(&client, &session, &page_tag, last_request_unix).await {
                Ok(page) => {
                    println!(
                        "分页: has_more={} page_tag={:?} request_unix={}",
                        page.page.has_more, page.page.page_tag, page.page.request_unix
                    );
                    println!("共 {} 条", page.items.len());
                    for item in page.items.iter().take(5) {
                        print_userlike_item(item);
                    }
                }
                Err(err) => println!("失败: {err}"),
            }
        }
        Some("topiclist") => {
            println!("== 热门话题榜 topicList ==");
            match topic_list::get_topic_list(&client, &session).await {
                Ok(topics) => {
                    println!("共 {} 个话题", topics.len());
                    for topic in topics.iter().take(5) {
                        print_topic(topic);
                    }
                }
                Err(err) => println!("失败: {err}"),
            }
        }
        Some("bang") => match args.get(1).map(String::as_str) {
            Some("thread") => {
                let tab = args.get(2).map(String::as_str).unwrap_or("thread_uv_num");
                println!("== 帖子热榜 threadbang tab_code={tab} ==");
                print_feed_page(bang::get_thread_bang(&client, &session, tab).await);
            }
            Some("forum") => {
                let tab = args.get(2).map(String::as_str).unwrap_or("forum_like_num");
                println!("== 吧热榜 forumbang tab_code={tab} ==");
                match bang::get_forum_bang(&client, &session, tab).await {
                    Ok(forums) => {
                        println!("共 {} 个吧", forums.len());
                        for forum in forums.iter().take(5) {
                            print_forum(forum);
                        }
                    }
                    Err(err) => println!("失败: {err}"),
                }
            }
            _ => usage(),
        },
        _ => usage(),
    }
}

fn print_feed_page(result: Result<FeedPage, TiebaError>) {
    match result {
        Ok(page) => {
            println!(
                "分页: has_more={} page_tag={:?} request_unix={}",
                page.page.has_more, page.page.page_tag, page.page.request_unix
            );
            println!("共 {} 条", page.items.len());
            for item in page.items.iter().take(5) {
                print_thread(item);
            }
        }
        Err(err) => println!("失败（游客态预期内的业务错误也算结果）: {err}"),
    }
}

fn print_thread(item: &FeedThread) {
    println!(
        "- tid={} title={:?} summary={:?} forum={}/{} author={}/{} reply={} view={} agree={} last={}",
        item.id,
        item.title,
        truncate(&item.summary, 30),
        item.forum.name,
        item.forum.id,
        item.author.name,
        item.author.id,
        item.reply_num,
        item.view_num,
        item.agree_num,
        item.last_reply_time
    );
    if !item.thumbnails.is_empty() {
        println!("  thumbnails: {:?}", item.thumbnails);
    }
}

fn print_userlike_item(item: &UserLikeItem) {
    // 那一层可有可无：没有时说明是关注的人发的新帖
    match &item.post {
        Some(post) => println!(
            "- {}/{} 在帖 {}（{:?}，吧 {}）回复: {:?} 时间={}",
            post.author_name,
            post.author_id,
            item.thread.id,
            item.thread.title,
            item.thread.forum.name,
            truncate(&post.text, 40),
            post.time
        ),
        None => println!(
            "- 帖 {}（{:?}，吧 {}）作者 {}/{}（关注的人发帖，服务端未带那一层）",
            item.thread.id,
            item.thread.title,
            item.thread.forum.name,
            item.thread.author.name,
            item.thread.author.id
        ),
    }
}

fn print_topic(topic: &TopicItem) {
    println!(
        "- 话题 {} (id={}) 讨论={} tag={} desc={:?} pic={:?}",
        topic.topic_name,
        topic.topic_id,
        topic.discuss_num,
        topic.tag,
        truncate(&topic.topic_desc, 20),
        topic.topic_pic
    );
}

fn print_forum(forum: &BangForum) {
    println!(
        "- {} (id={}) 关注={} 上榜理由={:?}",
        forum.name, forum.id, forum.members, forum.score
    );
}

/// 截断过长文本，便于控制台查看。
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let cut: String = text.chars().take(max).collect();
        format!("{cut}…")
    }
}
