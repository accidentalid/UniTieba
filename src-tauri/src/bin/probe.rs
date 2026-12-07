//! 协议层探针：真实调用各通道，只读、无副作用（`login` 子命令除外，它会用文件里的凭据登录）。
//!
//! 用法：
//! - `probe threads <吧名> [页码]`（省略子命令时等价，如 `probe csgo 2`）
//! - `probe fid <吧名>`          web 通道查 fid（游客）
//! - `probe hybrid-search <词>`  hybrid/pc 通道游客搜索
//! - `probe url-check <url>`     URL 安全校验
//! - `probe login <文件路径>`    从文件读 BDUSS 调登录（绝不打印凭据）
//!
//! 设置环境变量 `UNITIEBA_BDUSS_FILE=<BDUSS 文件路径>` 后，`threads` 探针会先登录、
//! 以登录态运行（用来验证带凭据的请求），同样不打印凭据。

use std::path::PathBuf;

use unitieba_lib::api::login::login;
use unitieba_lib::api::threads::{ThreadSort, get_threads};
use unitieba_lib::http::{ApiClient, HybridMethod};
use unitieba_lib::net::validate_url;
use unitieba_lib::session::Session;
use unitieba_lib::store::{CredentialStore, FileStore};

const SEARCH_REFERER: &str = "https://tieba.baidu.com/f/search/res";

fn usage() -> ! {
    eprintln!(
        "用法: probe threads <吧名> [页码] | fid <吧名> | hybrid-search <词> | url-check <url> | login <文件路径>"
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

    let first = args.first().map(String::as_str);
    match first {
        Some("threads") => {
            let Some(fname) = args.get(1).cloned() else {
                usage()
            };
            let page: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            let session = probe_session(&client).await;
            threads(&client, &session, &fname, page).await;
        }
        Some("fid") => {
            let Some(fname) = args.get(1).cloned() else {
                usage()
            };
            fid(&client, &fname).await;
        }
        Some("hybrid-search") => {
            let Some(word) = args.get(1).cloned() else {
                usage()
            };
            hybrid_search(&client, &word).await;
        }
        Some("url-check") => {
            let Some(raw) = args.get(1).cloned() else {
                usage()
            };
            url_check(&raw);
        }
        Some("login") => {
            let Some(path) = args.get(1).cloned() else {
                usage()
            };
            login_probe(&client, &path).await;
        }
        // 兼容旧用法：第一个参数不是子命令时按 threads 处理
        Some(_) => {
            let fname = args[0].clone();
            let page: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let session = probe_session(&client).await;
            threads(&client, &session, &fname, page).await;
        }
        None => usage(),
    }
}

/// 设了 `UNITIEBA_BDUSS_FILE` 时先登录，让探针以登录态运行；否则是游客态。
/// 任何路径都不打印凭据，失败时退回游客态并说明原因。
async fn probe_session(client: &ApiClient) -> Session {
    let Ok(path) = std::env::var("UNITIEBA_BDUSS_FILE") else {
        return Session::default();
    };
    let mut session = Session::default();
    match FileStore(PathBuf::from(path)).load() {
        Ok(Some(creds)) => match login(client, creds.bduss()).await {
            Ok(result) => {
                session.creds = Some(result.creds);
                session.user = Some(result.user);
                session.tbs = result.tbs;
                eprintln!("（已用登录态运行）");
            }
            Err(err) => eprintln!("（登录失败，改用游客态: {err}）"),
        },
        Ok(None) => eprintln!("（UNITIEBA_BDUSS_FILE 指向的文件里没有 BDUSS，改用游客态）"),
        Err(err) => eprintln!("（读取凭据文件失败，改用游客态: {err}）"),
    }
    session
}

/// threads 子命令：protobuf 通道拉主题帖列表。
async fn threads(client: &ApiClient, session: &Session, fname: &str, page: u32) {
    match get_threads(client, session, fname, page, 20, ThreadSort::Reply, false).await {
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

/// fid 子命令：web 通道查吧 id。
async fn fid(client: &ApiClient, fname: &str) {
    let params = vec![
        ("fname".to_owned(), fname.to_owned()),
        ("ie".to_owned(), "utf-8".to_owned()),
    ];
    match client
        .web_get("/f/commit/share/fnameShareApi", &params, None)
        .await
    {
        Ok(value) => match value.pointer("/data/fid") {
            Some(fid) => println!("吧名: {fname}  fid: {fid}"),
            None => {
                eprintln!("响应缺少 data.fid");
                std::process::exit(1);
            }
        },
        Err(err) => {
            eprintln!("查询失败: {err}");
            std::process::exit(1);
        }
    }
}

/// hybrid-search 子命令：hybrid/pc 通道游客搜索。
async fn hybrid_search(client: &ApiClient, word: &str) {
    let params = vec![
        ("word".to_owned(), word.to_owned()),
        ("pn".to_owned(), "1".to_owned()),
        ("rn".to_owned(), "10".to_owned()),
        ("st".to_owned(), "2".to_owned()),
        ("tt".to_owned(), "1".to_owned()),
    ];
    match client
        .hybrid(
            "/mo/q/search/thread",
            &params,
            HybridMethod::Get,
            None,
            Some(SEARCH_REFERER),
        )
        .await
    {
        Ok(value) => {
            let titles: Vec<String> = value
                .pointer("/data/post_list")
                .and_then(serde_json::Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|item| {
                            item.get("title")
                                .and_then(serde_json::Value::as_str)
                                .map(str::to_owned)
                        })
                        .collect()
                })
                .unwrap_or_default();
            println!("搜索 \"{word}\"：{} 条结果", titles.len());
            for (i, title) in titles.iter().take(5).enumerate() {
                println!("{}. {}", i + 1, title);
            }
        }
        Err(err) => {
            // 游客被拒等业务错误原样打印错误码与信息，如实汇报
            eprintln!("搜索失败: {err}");
            std::process::exit(1);
        }
    }
}

/// url-check 子命令：打印 URL 安全校验通过与否。
fn url_check(raw: &str) {
    match validate_url(raw) {
        Ok(url) => println!(
            "通过: scheme={} host={}",
            url.scheme(),
            url.host_str().unwrap_or("")
        ),
        Err(err) => {
            println!("拒绝: {err}");
            std::process::exit(1);
        }
    }
}

/// login 子命令：从文件读 BDUSS 调登录（绝不打印凭据本身）。
async fn login_probe(client: &ApiClient, path: &str) {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(err) => {
            eprintln!("读取文件失败: {}", err.kind());
            std::process::exit(1);
        }
    };
    let Some(bduss) = raw.lines().map(str::trim).find(|line| !line.is_empty()) else {
        eprintln!("文件里没有 BDUSS");
        std::process::exit(1);
    };
    // 凭据只存在于本函数作用域，任何打印路径都不携带它
    match login(client, bduss).await {
        Ok(result) => {
            println!("uid: {}", result.user.uid);
            println!("用户名: {}", result.user.name);
            println!("portrait 长度: {}", result.user.portrait.len());
            println!("拿到 tbs: {}", result.tbs.is_some());
        }
        Err(err) => {
            eprintln!("登录失败: {err}");
            std::process::exit(1);
        }
    }
}
