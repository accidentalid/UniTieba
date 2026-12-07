//! 协议层探针：真实调用 get_threads，拉取指定吧的主题帖列表并打印摘要。
//!
//! 用法：`cargo run --bin probe -- <吧名> [页码]`（游客身份、只读、无副作用）。

use unitieba_lib::api::threads::{ThreadSort, get_threads};
use unitieba_lib::http::ApiClient;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(fname) = args.first().cloned() else {
        eprintln!("用法: probe <吧名> [页码]");
        std::process::exit(2);
    };
    let page: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);

    let client = match ApiClient::new() {
        Ok(client) => client,
        Err(err) => {
            eprintln!("创建客户端失败: {err}");
            std::process::exit(1);
        }
    };

    match get_threads(&client, &fname, page, 20, ThreadSort::Reply, false).await {
        Ok(result) => {
            println!(
                "吧名: {} (fid={})  总帖数: {}  第 {}/{} 页  has_more={}",
                result.forum.name,
                result.forum.id,
                result.page.total_count,
                result.page.current_page,
                result.page.total_page,
                result.page.has_more
            );
            println!("本页 {} 条，前 10 条:", result.threads.len());
            for (i, thread) in result.threads.iter().take(10).enumerate() {
                println!(
                    "{}. [回复 {}] {}  赞={} 作者={} 创建={}s 最后回复={}s{}{}",
                    i + 1,
                    thread.reply_num,
                    thread.title,
                    thread.agree,
                    thread.author_name,
                    thread.create_time,
                    thread.last_time,
                    if thread.is_top { " [置顶]" } else { "" },
                    if thread.is_good { " [精]" } else { "" },
                );
            }
        }
        Err(err) => {
            eprintln!("拉取失败: {err}");
            std::process::exit(1);
        }
    }
}
