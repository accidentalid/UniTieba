//! 贴吧客户端签名算法。
//!
//! 移植自 aiotieba `helper/crypto/sign.py`（The Unlicense）：
//! 对参数按 key 字典序排序后依次拼接 `k=v`（无分隔符，值取原始值、不做 URL 转义），
//! 追加盐后取 MD5 小写十六进制。

use md5::{Digest, Md5};

use crate::consts::APP_SALT;

/// 计算贴吧客户端签名：按 key 字典序排序拼接并加盐，返回小写 MD5 十六进制串。
///
/// 同一个 key 只应出现一次：这里只按 key 排序，重复 key 的先后顺序不确定。
pub fn compute_sign(pairs: &[(String, String)], salt: &str) -> String {
    // 按 key 排序；值保持原样，不做任何转义。
    let mut sorted: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    sorted.sort_unstable_by_key(|(k, _)| *k);

    let mut hasher = Md5::new();
    for (key, val) in sorted {
        hasher.update(key.as_bytes());
        hasher.update(b"=");
        hasher.update(val.as_bytes());
    }
    hasher.update(salt.as_bytes());

    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// 在参数列表末尾追加 `("sign", 计算出的 App 盐签名)` 后返回新列表。
pub fn sign_app(pairs: &[(String, String)]) -> Vec<(String, String)> {
    let mut signed = pairs.to_vec();
    signed.push(("sign".to_owned(), compute_sign(pairs, APP_SALT)));
    signed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    /// 期望值由独立实现（Node crypto / Python hashlib 等价逻辑）预先算出。
    #[test]
    fn 固定输入的md5期望值() {
        let pairs = pairs(&[("kw", "csgo"), ("pn", "1")]);
        assert_eq!(
            compute_sign(&pairs, "tiebaclient!!!"),
            "93f07ab0823c43b26791b94d27c05868"
        );
    }

    #[test]
    fn 空参数列表() {
        assert_eq!(
            compute_sign(&[], "tiebaclient!!!"),
            "8bafcaa5e0b396536d4d7878549705e5"
        );
    }

    #[test]
    fn 按key字典序排序() {
        // 乱序输入与有序输入必须得到同一签名（排序在拼接之前完成）。
        let sorted = pairs(&[("kw", "csgo"), ("pn", "1")]);
        let unsorted = pairs(&[("pn", "1"), ("kw", "csgo")]);
        assert_eq!(
            compute_sign(&sorted, "tiebaclient!!!"),
            compute_sign(&unsorted, "tiebaclient!!!")
        );
        assert_eq!(
            compute_sign(&unsorted, "tiebaclient!!!"),
            "93f07ab0823c43b26791b94d27c05868"
        );
    }

    #[test]
    fn 值不做url转义() {
        // 空格、&、= 等字符按原始值参与拼接，不进行百分号编码。
        let pairs = pairs(&[("kw", "a b&c=d"), ("tbs", "")]);
        assert_eq!(
            compute_sign(&pairs, "tiebaclient!!!"),
            "5cb80af3a0feda410b3254ed1762248e"
        );
    }

    #[test]
    fn sign_app追加sign字段() {
        let pairs = pairs(&[("kw", "csgo")]);
        let signed = sign_app(&pairs);
        assert_eq!(signed.len(), 2);
        assert_eq!(signed.last().unwrap().0, "sign");
        assert_eq!(signed.last().unwrap().1, compute_sign(&pairs, APP_SALT));
    }
}
