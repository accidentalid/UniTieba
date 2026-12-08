//! 设备标识：随机 `android_id` 与由它推出的 `cuid_galaxy2`。
//!
//! 照 aiotieba（The Unlicense）移植：`android_id` 是 8 字节随机数的 16 位十六进制
//! （`core/account.py::Account.android_id`，`random.randbytes(8).hex()`）；`cuid_galaxy2`
//! 由 `helper/crypto/csrc/tbcrypto/cuid.c::tbc_cuid_galaxy2` 推出，共 42 字符：
//! `md5("com.baidu" + android_id)` 的大写十六进制（32 位）+ `|V` + 这 32 位的 helios 哈希
//! （5 字节）的 base32（8 位）。
//!
//! 用法同 TiebaDesktop：点赞等接口的表单带 `cuid`（`tieba_apis.py::agree_thread_or_post`）。
//! 每次启动生成一次、不落盘——TiebaDesktop 每次启动都新建 aiotieba 账号对象，
//! 它的 `cuid` 同样每次启动都是新值。

use md5::{Digest, Md5};
use xxhash_rust::xxh32::Xxh32;

use crate::error::TiebaError;

/// `android_id` 的长度（`TBC_ANDROID_ID_SIZE`）。
const ANDROID_ID_LEN: usize = 16;

/// 生成一个随机 `android_id`：8 字节随机数的 16 位小写十六进制（对照 `random.randbytes(8).hex()`）。
pub fn random_android_id() -> String {
    let bytes = rand::random::<[u8; 8]>();
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 生成一个随机的 `cuid_galaxy2`（随机 `android_id` 推出）。应用启动时调用一次。
pub fn random_cuid() -> String {
    let android_id = random_android_id();
    // 随机生成的 android_id 恒为合法输入
    cuid_galaxy2(&android_id).expect("随机 android_id 应能推出 cuid_galaxy2")
}

/// 由 `android_id` 推出 `cuid_galaxy2`（42 字符，见模块注释）。
/// `android_id` 必须是 16 个 ASCII 字符（官方是 16 位十六进制；算法只按字节处理）。
pub fn cuid_galaxy2(android_id: &str) -> Result<String, TiebaError> {
    if android_id.len() != ANDROID_ID_LEN || !android_id.is_ascii() {
        return Err(TiebaError::InvalidInput(format!(
            "android_id 必须是 {ANDROID_ID_LEN} 个 ASCII 字符，实际长度 {}",
            android_id.len()
        )));
    }
    let mut src = Vec::with_capacity(9 + ANDROID_ID_LEN);
    src.extend_from_slice(b"com.baidu");
    src.extend_from_slice(android_id.as_bytes());
    let md5 = Md5::digest(&src);

    let mut out = String::with_capacity(42);
    for byte in md5 {
        out.push_str(&format!("{byte:02X}"));
    }
    // helios 只覆盖前 32 字节（MD5 十六进制），不含分隔符 `|V`
    let helios = helios_hash(out.as_bytes());
    out.push_str("|V");
    out.push_str(&base32_encode(&helios));
    Ok(out)
}

/// helios 哈希（`tbc_heliosHash`）：CRC-32 与 xxHash32 轮番搅动一个 40 位的 `sec`，输出它的低 5 字节。
/// `src` 不能为空（base32 与 xxHash 的用法都依赖至少一个字节）。
fn helios_hash(src: &[u8]) -> [u8; 5] {
    const STEP: usize = 5;
    let mut buffer = [0u8; STEP * 4];
    buffer[..STEP].fill(u8::MAX);
    let mut sec: u64 = (1 << 40) - 1;

    // 第一轮：CRC-32
    let mut crc = crc32(src, 0);
    crc = crc32(&buffer[..STEP], crc);
    helios_update(&mut sec, crc, 8, false);
    write_buffer(&mut buffer[STEP..STEP * 2], sec);

    // 第二轮：xxHash32
    let mut step_two = Xxh32::new(0);
    step_two.update(src);
    step_two.update(&buffer[..STEP * 2]);
    // 第三轮接着第二轮的中间状态继续，所以先留一份副本
    let mut step_three = step_two.clone();
    helios_update(&mut sec, step_two.digest(), 0, true);
    write_buffer(&mut buffer[STEP * 2..STEP * 3], sec);

    // 第三轮：xxHash32
    step_three.update(&buffer[STEP * 2..STEP * 3]);
    helios_update(&mut sec, step_three.digest(), 1, true);
    write_buffer(&mut buffer[STEP * 3..], sec);

    // 第四轮：CRC-32，从第一轮的结果续算
    let crc = crc32(&buffer[STEP..], crc);
    helios_update(&mut sec, crc, 7, true);

    let mut out = [0u8; 5];
    write_buffer(&mut out, sec);
    out
}

/// `__tbc_update`：把 `sec` 自 `start` 位起的 32 位与哈希值按位异或（`xor`）或相与后写回。
fn helios_update(sec: &mut u64, hash_val: u32, start: u32, xor: bool) {
    let window = (*sec >> start) & u64::from(u32::MAX);
    let merged = if xor {
        window ^ u64::from(hash_val)
    } else {
        window & u64::from(hash_val)
    };
    let slot = u64::from(u32::MAX) << start;
    *sec = (*sec & !slot) | (merged << start);
}

/// `__tbc_writeBuffer`：取 `sec` 的低 5 字节，小端序写入。
fn write_buffer(dst: &mut [u8], sec: u64) {
    for (i, slot) in dst.iter_mut().enumerate() {
        *slot = (sec >> (8 * i)) as u8;
    }
}

/// CRC-32（IEEE，多项式 0xEDB88320）查表：与 `tbc_crc32Table` 相同，这里由多项式在编译期生成。
const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 != 0 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
};

/// `tbc_crc32`：以 `prev_val` 为起点续算 CRC-32（起点为 0 时就是标准 CRC-32）。
fn crc32(src: &[u8], prev_val: u32) -> u32 {
    let mut crc = !prev_val;
    for &byte in src {
        crc = (crc >> 8) ^ CRC32_TABLE[((crc & 0xFF) ^ u32::from(byte)) as usize];
    }
    !crc
}

/// `tbc_base32_encode`：RFC 4648 字母表的高位优先 base32，不带 `=` 填充。`src` 不能为空。
fn base32_encode(src: &[u8]) -> String {
    const TABLE: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut buffer = u32::from(src[0]);
    let mut next = 1;
    let mut bits_left = 8;
    let mut out = Vec::new();
    while bits_left > 0 || next < src.len() {
        if bits_left < 5 {
            if next < src.len() {
                buffer = (buffer << 8) | u32::from(src[next]);
                next += 1;
                bits_left += 8;
            } else {
                let pad = 5 - bits_left;
                buffer <<= pad;
                bits_left += pad;
            }
        }
        let index = 0x1F & (buffer >> (bits_left - 5));
        bits_left -= 5;
        out.push(TABLE[index as usize]);
    }
    String::from_utf8(out).expect("base32 字母表全是 ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 期望值取自 aiotieba `tests/test_crypto.py::test_clib`。
    #[test]
    fn 与aiotieba的校验向量一致() {
        assert_eq!(
            cuid_galaxy2("6723280942424242").unwrap(),
            "06C7F37D41256F25FABA97B885DB6EFB|VAPUDW7TA"
        );
    }

    #[test]
    fn 随机值的形态() {
        let android_id = random_android_id();
        assert_eq!(android_id.len(), 16);
        assert!(
            android_id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );

        let cuid = random_cuid();
        assert_eq!(cuid.len(), 42);
        assert!(cuid.is_ascii());
        assert_eq!(&cuid[32..34], "|V");
        // 前 32 位是 MD5 的大写十六进制，后 8 位是 base32 字母表
        assert!(
            cuid[..32]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b))
        );
        assert!(cuid[34..].bytes().all(is_base32));
        assert_ne!(random_cuid(), cuid);
    }

    fn is_base32(byte: u8) -> bool {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".contains(&byte)
    }

    #[test]
    fn 非法android_id被拒绝() {
        for bad in [
            "",
            "short",
            "672328094242424",
            "67232809424242422",
            "67232809424242é2",
        ] {
            assert!(
                matches!(cuid_galaxy2(bad), Err(TiebaError::InvalidInput(_))),
                "{bad:?} 应被拒绝"
            );
        }
    }

    #[test]
    fn crc32标准向量() {
        assert_eq!(crc32(b"123456789", 0), 0xCBF4_3926);
        // 以中间结果为起点续算，等于对拼接后的整体计算
        let head = crc32(b"12345", 0);
        assert_eq!(crc32(b"6789", head), 0xCBF4_3926);
    }
}
