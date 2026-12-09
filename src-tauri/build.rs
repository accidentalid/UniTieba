//! 构建脚本：编译贴吧协议 proto（protox → prost-build），然后执行 tauri-build。

use std::path::{Path, PathBuf};

fn main() {
    // 只要输出过 rerun-if-changed，cargo 就不再默认"任何文件变化都重跑"，
    // 所以相关输入都要显式声明（tauri_build::build 会补上它自己关心的那些）。
    println!("cargo:rerun-if-changed=proto");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=UNITIEBA_BUILD_TAG");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_TYPE");

    println!("cargo:rustc-env=UNITIEBA_BUILD_TAG={}", detect_build_tag());

    let proto_dir = Path::new("proto");
    let proto_files = list_protos(proto_dir);

    let file_descriptors = protox::compile(&proto_files, [proto_dir]).expect("proto 编译失败");

    prost_build::Config::new()
        .compile_fds(file_descriptors)
        .expect("prost 代码生成失败");

    tauri_build::build()
}

/// 列出 `proto/` 下全部 `.proto`，按文件名排序以保证生成结果稳定；读取出错直接让构建失败。
fn list_protos(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).expect("读取 proto 目录失败");
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.expect("读取 proto 目录条目失败").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "proto"))
        .collect();
    files.sort();
    files
}

fn detect_build_tag() -> String {
    if let Ok(explicit) = std::env::var("UNITIEBA_BUILD_TAG")
        && !explicit.trim().is_empty()
    {
        return explicit.trim().to_owned();
    }
    if let (Ok(ref_type), Ok(ref_name)) = (
        std::env::var("GITHUB_REF_TYPE"),
        std::env::var("GITHUB_REF_NAME"),
    ) && ref_type == "tag"
        && !ref_name.trim().is_empty()
    {
        return ref_name.trim().to_owned();
    }
    if let Ok(output) = std::process::Command::new("git")
        .args(["describe", "--tags", "--exact-match"])
        .output()
        && output.status.success()
    {
        let tag = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !tag.is_empty() {
            return tag;
        }
    }
    format!("v{}", env!("CARGO_PKG_VERSION"))
}
