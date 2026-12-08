//! 扫码登录冒烟探针：游客态真实调用，但没有人扫码，走不完登录。
//!
//! 用法：
//! - `probe_login_qr start`  走完取码三步（BAIDUID / getqrcode / getapi），
//!   只打印非敏感信息：图片字节数、是否 PNG 魔数开头、有效秒数、轮询间隔。
//! - `probe_login_qr poll`   取码后立刻轮询一次 unicast，预期输出「等待扫码」。
//!   注意 `channel/unicast` 是长轮询：无人扫码时服务端挂住约 30 秒才返回，
//!   这一步约需 30 秒。
//!
//! 不会尝试完成登录；绝不打印二维码图片、sign、token、一次性凭据或任何
//! Set-Cookie 原文（长度也不打，探针里轮询状态根本不落盘）。

use unitieba_lib::api::login_qr::{self, QrStatus};
use unitieba_lib::http::ApiClient;

/// PNG 文件魔数。
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn usage() -> ! {
    eprintln!("用法: probe_login_qr start | poll");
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

    match args.first().map(String::as_str) {
        Some("start") => {
            println!("== 扫码登录 start（取 BAIDUID / 二维码 / token） ==");
            match login_qr::qr_start(&client).await {
                Ok((view, _state)) => {
                    // 只打印字节数与魔数，不打印图片内容与轮询状态
                    println!(
                        "二维码图片 {} 字节，PNG 魔数={}",
                        view.image_png.len(),
                        view.image_png.starts_with(&PNG_MAGIC)
                    );
                    println!(
                        "预计有效 {} 秒，建议轮询间隔 {} 毫秒",
                        view.valid_secs, view.poll_interval_ms
                    );
                    println!("轮询状态已保留在 Rust 侧（sign / token / Cookie 不打印）");
                }
                Err(err) => println!("失败（游客态预期内的失败也算结果）: {err}"),
            }
        }
        Some("poll") => {
            println!("== 扫码登录 poll（取码后立刻轮询一次，无人扫码约 30 秒返回） ==");
            match login_qr::qr_start(&client).await {
                Ok((view, mut state)) => {
                    println!(
                        "二维码图片 {} 字节，PNG 魔数={}",
                        view.image_png.len(),
                        view.image_png.starts_with(&PNG_MAGIC)
                    );
                    match login_qr::qr_poll(&client, &mut state).await {
                        Ok(status) => match status {
                            QrStatus::Waiting => {
                                println!("轮询状态: 等待扫码（没人扫码时的预期结果）")
                            }
                            QrStatus::Scanned => println!("轮询状态: 已扫码待确认"),
                            QrStatus::Confirmed => println!("轮询状态: 已确认"),
                            QrStatus::Expired => println!("轮询状态: 二维码已失效"),
                        },
                        Err(err) => println!("轮询失败: {err}"),
                    }
                }
                Err(err) => println!("取码失败: {err}"),
            }
        }
        _ => usage(),
    }
}
