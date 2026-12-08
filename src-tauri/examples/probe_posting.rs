//! 发帖类接口 dry-run 探针：只构造请求并打印「将要发送」的字段名与字节数，
//! **不发送任何请求**；游客态即可（没有 BDUSS / tbs 时照常构造，凭据位置显示为空）。
//!
//! 用法：
//! - `probe_posting reply <fid> <吧名> <tid> <thread|floor|subpost> [post_id] [sub_post_id] [reply_user_id]`
//!   构造回复请求（protobuf）：打印业务字段与编码后的字节数。
//!   `floor` 必须带 post_id；`subpost` 必须带 post_id 与 sub_post_id。
//! - `probe_posting thread <fid> <吧名> [标题] [正文]`
//!   构造发新帖请求（protobuf）：标题缺省发无标题模式，正文缺省用占位文案。
//! - `probe_posting upload <图片路径> <宽> <高> [吧名]`
//!   构造图片上传请求（multipart）：打印表单字段名与各字段字节数、文件部件字节数。
//!
//! 输出只含字段名、字节数与非敏感业务值（吧名 / 尺寸 / 尾注），凭据字段
//! （BDUSS / stoken / tbs / sign）一律只显示名字与字节数。
//!
//! 本探针不发网络请求，设不设 `UNITIEBA_BDUSS_FILE` 都不影响行为
//! （不读凭据文件，恒为游客态构造）。

use std::path::PathBuf;

use unitieba_lib::api::posting::reply::build_add_post_request;
use unitieba_lib::api::posting::thread::build_add_thread_request;
use unitieba_lib::api::posting::upload::{PictureWatermark, build_upload_form};
use unitieba_lib::api::posting::{NewThreadInput, ReplyInput, ReplyTarget};
use unitieba_lib::error::TiebaError;
use unitieba_lib::http::{build_multipart_body, sign_app_fields};
use unitieba_lib::session::Session;

fn usage() -> ! {
    eprintln!(
        "用法: probe_posting reply <fid> <吧名> <tid> <thread|floor|subpost> [post_id] [sub_post_id] [reply_user_id]\n\
         | probe_posting thread <fid> <吧名> [标题] [正文]\n\
         | probe_posting upload <图片路径> <宽> <高> [吧名]\n\
       （dry-run：只构造请求打印字段名与字节数，不发送）"
    );
    std::process::exit(2);
}

fn arg_or_usage(args: &[String], index: usize, what: &str) -> String {
    args.get(index).cloned().unwrap_or_else(|| {
        eprintln!("缺少 {what}");
        usage()
    })
}

fn num_or_usage(args: &[String], index: usize, what: &str) -> i64 {
    let raw = arg_or_usage(args, index, what);
    raw.parse().unwrap_or_else(|_| {
        eprintln!("{what} 必须是数字: {raw}");
        usage()
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let session = Session::default();
    let Some(cmd) = args.first().cloned() else {
        usage()
    };
    let rest = &args[1..];
    if let Err(err) = match cmd.as_str() {
        "reply" => reply_probe(&session, rest),
        "thread" => thread_probe(&session, rest),
        "upload" => upload_probe(&session, rest),
        _ => usage(),
    } {
        eprintln!("构造失败: {err}");
        std::process::exit(1);
    }
}

/// 打印 proto 请求的字段名与编码字节数（凭据字段只显示名字）。
fn print_proto(path: &str, cmd: u32, fields: &[(&str, String)], encoded_len: usize) {
    println!("接口 {path}（cmd={cmd}，protobuf 通道）");
    for (name, value) in fields {
        let sensitive = matches!(*name, "common.BDUSS" | "common.stoken" | "common.tbs");
        if sensitive {
            println!("  {name}: <{} 字节>", value.len());
        } else {
            println!("  {name}: {value}");
        }
    }
    println!("编码后请求体 {encoded_len} 字节");
}

fn reply_probe(session: &Session, args: &[String]) -> Result<(), TiebaError> {
    let fid = num_or_usage(args, 0, "fid");
    let forum_name = arg_or_usage(args, 1, "吧名");
    let tid = num_or_usage(args, 2, "tid");
    let target = match arg_or_usage(args, 3, "回复目标").as_str() {
        "thread" => ReplyTarget::Thread,
        "floor" => ReplyTarget::Floor {
            post_id: num_or_usage(args, 4, "post_id"),
            reply_user_id: args.get(6).and_then(|v| v.parse().ok()),
        },
        "subpost" => ReplyTarget::SubPost {
            post_id: num_or_usage(args, 4, "post_id"),
            sub_post_id: num_or_usage(args, 5, "sub_post_id"),
            reply_user_id: args.get(6).and_then(|v| v.parse().ok()),
        },
        _ => usage(),
    };
    let input = ReplyInput {
        forum_id: fid,
        forum_name,
        thread_id: tid,
        target,
        content: "probe_posting dry-run 正文".to_owned(),
    };
    let request = build_add_post_request(session, &input, None)?;
    let data = request.data.clone().unwrap_or_default();
    let fields = [
        (
            "common.BDUSS",
            data.common
                .as_ref()
                .map(|c| c.bduss.clone())
                .unwrap_or_default(),
        ),
        (
            "common.stoken",
            data.common
                .as_ref()
                .map(|c| c.stoken.clone())
                .unwrap_or_default(),
        ),
        (
            "common.tbs",
            data.common
                .as_ref()
                .map(|c| c.tbs.clone())
                .unwrap_or_default(),
        ),
        ("post_from", data.post_from.clone()),
        ("barrage_time", data.barrage_time.clone()),
        ("quote_id", data.quote_id.clone()),
        ("repostid", data.repostid.clone()),
        ("sub_post_id", data.sub_post_id.clone()),
        ("reply_uid", data.reply_uid.clone()),
        ("floor_num", data.floor_num.clone()),
        ("tid", data.tid.clone()),
        ("fid", data.fid.clone()),
        ("from_fourm_id", data.from_fourm_id.clone()),
        ("kw", data.kw.clone()),
        ("content", data.content.clone()),
        ("name_show", data.name_show.clone()),
        ("anonymous", data.anonymous.clone()),
        ("vcode_tag", data.vcode_tag.clone()),
        ("new_vcode", data.new_vcode.clone()),
        ("entrance_type", data.entrance_type.clone()),
        ("with_tail", data.with_tail.to_string()),
    ];
    let encoded = prost::Message::encode_to_vec(&request);
    print_proto("/c/c/post/add", 309731, &fields, encoded.len());
    Ok(())
}

fn thread_probe(session: &Session, args: &[String]) -> Result<(), TiebaError> {
    let input = NewThreadInput {
        forum_id: num_or_usage(args, 0, "fid"),
        forum_name: arg_or_usage(args, 1, "吧名"),
        title: args.get(2).cloned().unwrap_or_default(),
        content: args
            .get(3)
            .cloned()
            .unwrap_or_else(|| "probe_posting dry-run 正文".to_owned()),
        is_question: false,
        hide_in_homepage: false,
        content_statement: String::new(),
        tab: None,
    };
    let request = build_add_thread_request(session, &input, None)?;
    let data = request.data.clone().unwrap_or_default();
    let fields = [
        (
            "common.BDUSS",
            data.common
                .as_ref()
                .map(|c| c.bduss.clone())
                .unwrap_or_default(),
        ),
        (
            "common.stoken",
            data.common
                .as_ref()
                .map(|c| c.stoken.clone())
                .unwrap_or_default(),
        ),
        (
            "common.tbs",
            data.common
                .as_ref()
                .map(|c| c.tbs.clone())
                .unwrap_or_default(),
        ),
        ("title", data.title.clone()),
        ("content", data.content.clone()),
        ("is_ntitle", data.is_ntitle.clone()),
        ("is_question", data.is_question.to_string()),
        ("is_hide", data.is_hide.clone()),
        ("fid", data.fid.clone()),
        ("kw", data.kw.clone()),
        ("name_show", data.name_show.clone()),
        ("call_from", data.call_from.clone()),
        ("ext", data.ext.clone()),
    ];
    let encoded = prost::Message::encode_to_vec(&request);
    print_proto("/c/c/thread/add", 309730, &fields, encoded.len());
    Ok(())
}

fn upload_probe(session: &Session, args: &[String]) -> Result<(), TiebaError> {
    let path = PathBuf::from(arg_or_usage(args, 0, "图片路径"));
    let width = num_or_usage(args, 1, "宽").max(0) as u32;
    let height = num_or_usage(args, 2, "高").max(0) as u32;
    let forum_name = args.get(3).cloned().unwrap_or_default();
    let bytes = std::fs::read(&path).map_err(|err| {
        TiebaError::InvalidInput(format!("读取图片失败（dry-run 只在本地读文件）: {err}"))
    })?;
    println!(
        "接口 /c/s/uploadPicture（multipart 通道）图片 {} 字节",
        bytes.len()
    );
    let image = unitieba_lib::api::posting::upload::ImageUpload {
        bytes,
        width,
        height,
        forum_name,
        watermark: PictureWatermark::None,
        save_origin: false,
    };
    // 公共参数的补全与 App 盐签名由通道（ApiClient::app_multipart）统一完成，这里手工走一遍
    let form = sign_app_fields(&build_upload_form(session, &image)?);
    for (name, value) in &form {
        // 凭据与签名字段只显示字节数，不显示内容
        if matches!(name.as_str(), "BDUSS" | "stoken" | "sign") {
            println!("  {name}: <{} 字节>", value.len());
        } else {
            println!("  {name}: {value}");
        }
    }
    let body = build_multipart_body("--------7da3d81520810*", &form, "chunk", &image.bytes);
    println!("multipart 请求体 {} 字节", body.len());
    Ok(())
}
