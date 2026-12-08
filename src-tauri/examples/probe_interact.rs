//! 互动类接口冒烟探针：真实调用 interact 模块各写接口。
//!
//! 用法（每个接口一个子命令）：
//! - `probe_interact agree <tid> <pid> <thread|floor|comment> <like|dislike|undo|undo-dislike>`
//!   点赞 / 踩 / 撤销（动作必填；服务端对点赞有频控，别连着跑）
//! - `probe_interact store <tid> <pid>`            收藏帖子
//! - `probe_interact unstore <tid> [fid]`          取消收藏
//! - `probe_interact storelist [offset] [rn]`      收藏列表
//! - `probe_interact follow-forum <fid>`           关注吧
//! - `probe_interact unfollow-forum <fid>`         取消关注吧
//! - `probe_interact follow-user <portrait>`       关注用户
//! - `probe_interact unfollow-user <portrait>`     取消关注用户
//! - `probe_interact sign <fid> <吧名>`            单吧签到
//! - `probe_interact msign <fid[,fid…]>`           一键签到（至多 50 个）。
//!   **注意：fid 列表不限制范围，服务端会给该账号全部关注的吧签到**，不可撤销
//! - `probe_interact msign-quota`                  一键签到配额
//! - `probe_interact signlist [页] [数量]`         今天各吧签到状态列表
//! - `probe_interact black <uid> <0|1> <0|1> <0|1>` 拉黑（follow interact chat 三个开关必填；全 0 取消拉黑）
//! - `probe_interact black-info <uid>`             拉黑状态查询
//! - `probe_interact report <pid>`                 举报入口页地址
//!
//! 默认游客态；设了 `UNITIEBA_BDUSS_FILE`（仅调试构建生效）时先登录、以登录态运行。
//! 游客态下各写接口预期拿到服务端的「未登录」类错误（用于验证通道连通）。

use unitieba_lib::api::interact::agree::agree;
use unitieba_lib::api::interact::blacklist::{get_black_info, set_blacklist};
use unitieba_lib::api::interact::follow::{
    follow_forum, follow_user, unfollow_forum, unfollow_user,
};
use unitieba_lib::api::interact::report::get_report_url;
use unitieba_lib::api::interact::sign::{
    get_msign_quota, get_today_sign_list, sign_forum, sign_forums,
};
use unitieba_lib::api::interact::store::{get_stored_threads, store_thread, unstore_thread};
use unitieba_lib::api::interact::{AgreeAction, AgreeTarget, BlacklistPermissions};
use unitieba_lib::error::TiebaError;
use unitieba_lib::http::ApiClient;
use unitieba_lib::probe_support;
use unitieba_lib::session::Session;

fn usage() -> ! {
    eprintln!(
        "用法: probe_interact agree <tid> <pid> <thread|floor|comment> <like|dislike|undo|undo-dislike> | \
         store <tid> <pid> | unstore <tid> [fid] | storelist [offset] [rn] | \
         follow-forum <fid> | unfollow-forum <fid> | follow-user <portrait> | unfollow-user <portrait> | \
         sign <fid> <吧名> | msign <fid[,fid…]> | msign-quota | signlist [页] [数量] | \
         black <uid> <0|1> <0|1> <0|1> | black-info <uid> | report <pid>"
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
        "agree" => agree_probe(&client, &session, rest).await,
        "store" => store_probe(&client, &session, rest).await,
        "unstore" => unstore_probe(&client, &session, rest).await,
        "storelist" => storelist_probe(&client, &session, rest).await,
        "follow-forum" => follow_forum_probe(&client, &session, rest).await,
        "unfollow-forum" => unfollow_forum_probe(&client, &session, rest).await,
        "follow-user" => follow_user_probe(&client, &session, rest).await,
        "unfollow-user" => unfollow_user_probe(&client, &session, rest).await,
        "sign" => sign_probe(&client, &session, rest).await,
        "msign" => msign_probe(&client, &session, rest).await,
        "msign-quota" => msign_quota_probe(&client, &session).await,
        "signlist" => signlist_probe(&client, &session, rest).await,
        "black" => black_probe(&client, &session, rest).await,
        "black-info" => black_info_probe(&client, &session, rest).await,
        "report" => report_probe(&client, &session, rest).await,
        _ => usage(),
    };

    if let Err(err) = result {
        // 错误信息不含凭据（错误码 + 文案），完整输出即冒烟结果
        eprintln!("失败: {err}");
        if let TiebaError::Api { code, .. } = &err {
            eprintln!("（业务错误码 {code}）");
        }
        std::process::exit(1);
    }
}

fn arg_or_usage(args: &[String], index: usize) -> String {
    match args.get(index) {
        Some(value) => value.clone(),
        None => usage(),
    }
}

fn num_or_usage(args: &[String], index: usize, what: &str) -> i64 {
    let raw = arg_or_usage(args, index);
    raw.parse().unwrap_or_else(|_| {
        eprintln!("{what} 必须是数字: {raw}");
        std::process::exit(2);
    })
}

fn opt_num(args: &[String], index: usize) -> Option<i64> {
    args.get(index).and_then(|s| s.parse().ok())
}

/// 可选的非负整数参数（页码 / 数量）；负数或超出范围报错，不回绕。
fn opt_u32(args: &[String], index: usize, default: u32, what: &str) -> Result<u32, TiebaError> {
    match args.get(index) {
        None => Ok(default),
        Some(raw) => raw
            .parse()
            .map_err(|_| TiebaError::InvalidInput(format!("{what} 必须是非负整数: {raw}"))),
    }
}

/// 必填的 0|1 开关参数。
fn flag(args: &[String], index: usize) -> bool {
    match args.get(index).map(String::as_str) {
        Some("0") => false,
        Some("1") => true,
        _ => usage(),
    }
}

async fn agree_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let thread_id = num_or_usage(args, 0, "tid");
    let post_id = num_or_usage(args, 1, "pid");
    let target = match args.get(2).map(String::as_str) {
        Some("thread") => AgreeTarget::Thread {
            thread_id,
            first_floor_pid: post_id,
        },
        Some("floor") => AgreeTarget::Floor { thread_id, post_id },
        Some("comment") => AgreeTarget::Comment { thread_id, post_id },
        _ => usage(),
    };
    // 动作必填：这是写操作，不给默认值
    let action = match args.get(3).map(String::as_str) {
        Some("like") => AgreeAction::Like,
        Some("dislike") => AgreeAction::Dislike,
        Some("undo") => AgreeAction::Undo,
        Some("undo-dislike") => AgreeAction::UndoDislike,
        _ => usage(),
    };
    // 设备标识：应用里每次启动生成一次（AppState.cuid），探针同样临时生成一个
    let cuid = unitieba_lib::device::random_cuid();
    let result = agree(client, session, &cuid, target, action).await?;
    println!(
        "点赞成功：score={} 首次点赞={}",
        result.score, result.is_first_agree
    );
    Ok(())
}

async fn store_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    store_thread(
        client,
        session,
        num_or_usage(args, 0, "tid"),
        num_or_usage(args, 1, "pid"),
    )
    .await?;
    println!("收藏成功");
    Ok(())
}

async fn unstore_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let forum_id = opt_num(args, 1);
    unstore_thread(client, session, num_or_usage(args, 0, "tid"), forum_id).await?;
    println!(
        "取消收藏成功（fid={}）",
        forum_id.map_or_else(|| "null".to_owned(), |fid| fid.to_string())
    );
    Ok(())
}

async fn storelist_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let offset = opt_u32(args, 0, 0, "offset")?;
    let rn = opt_u32(args, 1, 20, "rn")?;
    let page = get_stored_threads(client, session, offset, rn).await?;
    println!("收藏列表（offset={offset}，{} 条）：", page.items.len());
    for (i, item) in page.items.iter().enumerate() {
        println!(
            "{}. [{}吧 tid={}] {}  最新楼层={} 新回复={} 已删={}",
            i + 1 + offset as usize,
            item.forum_name,
            item.thread_id,
            if item.title.is_empty() {
                "(无标题)"
            } else {
                &item.title
            },
            item.post_no,
            item.new_post_count,
            item.is_deleted,
        );
    }
    Ok(())
}

async fn follow_forum_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let fid = num_or_usage(args, 0, "fid");
    follow_forum(client, session, fid).await?;
    println!("关注吧成功（fid={fid}）");
    Ok(())
}

async fn unfollow_forum_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let fid = num_or_usage(args, 0, "fid");
    unfollow_forum(client, session, fid).await?;
    println!("取消关注吧成功（fid={fid}）");
    Ok(())
}

async fn follow_user_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let portrait = arg_or_usage(args, 0);
    follow_user(client, session, &portrait).await?;
    println!("关注用户成功（portrait 长度 {}）", portrait.len());
    Ok(())
}

async fn unfollow_user_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let portrait = arg_or_usage(args, 0);
    unfollow_user(client, session, &portrait).await?;
    println!("取消关注用户成功（portrait 长度 {}）", portrait.len());
    Ok(())
}

async fn sign_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let fid = num_or_usage(args, 0, "fid");
    let fname = arg_or_usage(args, 1);
    let result = sign_forum(client, session, fid, &fname).await?;
    if result.sign_bonus_point == 0 {
        // 当天已签过时经验为 0（或服务端没给），与「签到成功」区分开
        println!(
            "今天在 {fname} 已经签过（经验 +0）：连续{}天 头衔={}",
            result.cont_sign_num, result.level_name
        );
        return Ok(());
    }
    println!(
        "签到成功：吧={fname} 经验+{} 连续{}天 签到时间={}s 头衔={}（升级还需{}）",
        result.sign_bonus_point,
        result.cont_sign_num,
        result.sign_time,
        result.level_name,
        result.levelup_score,
    );
    Ok(())
}

async fn msign_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let raw = arg_or_usage(args, 0);
    let forum_ids: Vec<i64> = raw
        .split(',')
        .map(|s| s.trim().parse())
        .collect::<Result<_, _>>()
        .unwrap_or_else(|_| {
            eprintln!("fid 列表必须是逗号分隔的数字: {raw}");
            std::process::exit(2);
        });
    let result = sign_forums(client, session, &forum_ids).await?;
    if let Some(refusal) = &result.refusal {
        println!("一键签到未执行：{refusal}");
    }
    println!("一键签到 {} 个吧：", result.results.len());
    for (i, item) in result.results.iter().enumerate() {
        println!(
            "{}. {} (fid={}) signed={} 连续={}天 经验={} {}",
            i + 1,
            item.forum_name,
            item.forum_id,
            item.signed,
            item.sign_day_count,
            item.cur_score,
            match (&item.error_no, &item.error_message) {
                (Some(no), Some(msg)) => format!("错误[{no}] {msg}"),
                (Some(no), None) => format!("错误[{no}]"),
                _ => String::new(),
            },
        );
    }
    Ok(())
}

async fn msign_quota_probe(client: &ApiClient, session: &Session) -> Result<(), TiebaError> {
    let quota = get_msign_quota(client, session).await?;
    println!(
        "一键签到配额：覆盖等级 ≥{}，最多 {} 个吧",
        quota.level, quota.max_forums
    );
    Ok(())
}

async fn signlist_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let page = opt_u32(args, 0, 1, "页")?;
    let rn = opt_u32(args, 1, 50, "数量")?;
    let result = get_today_sign_list(client, session, page, rn).await?;
    let signed = result.forums.iter().filter(|f| f.signed_today).count();
    println!(
        "关注吧签到状态（第 {page} 页，{} 个吧，已签 {signed} 个，has_more={}）：",
        result.forums.len(),
        result.has_more
    );
    for (i, forum) in result.forums.iter().enumerate() {
        println!(
            "{}. {} (fid={}) 等级={} 今日{}",
            i + 1,
            forum.forum_name,
            forum.forum_id,
            forum.level_id,
            if forum.signed_today {
                "已签"
            } else {
                "未签"
            },
        );
    }
    Ok(())
}

async fn black_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let uid = num_or_usage(args, 0, "uid");
    // 三个开关必填：缺省按 0 处理会让「只想查用法」变成一次取消拉黑
    let permissions = BlacklistPermissions {
        follow: flag(args, 1),
        interact: flag(args, 2),
        chat: flag(args, 3),
    };
    set_blacklist(client, session, uid, permissions).await?;
    println!(
        "拉黑设置成功（uid={uid} follow={} interact={} chat={}）",
        permissions.follow, permissions.interact, permissions.chat
    );
    Ok(())
}

async fn black_info_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let uid = num_or_usage(args, 0, "uid");
    let perms = get_black_info(client, session, uid).await?;
    println!(
        "uid={uid} 拉黑状态：follow={} interact={} chat={}",
        perms.follow, perms.interact, perms.chat
    );
    Ok(())
}

async fn report_probe(
    client: &ApiClient,
    session: &Session,
    args: &[String],
) -> Result<(), TiebaError> {
    let pid = num_or_usage(args, 0, "pid");
    let info = get_report_url(client, session, pid).await?;
    println!("举报页地址（pid={pid}）：{}", info.url);
    Ok(())
}
