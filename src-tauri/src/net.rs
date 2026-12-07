//! URL 安全校验（AGENTS.md 规则 2 的落地）。
//!
//! Rust 侧发起的任何**非常量** URL 请求（下载图片/视频、二维码图、checkurl 解包等）
//! 必须先过 [`validate_url`]，再交给 HTTP 客户端。
//!
//! 注意：本模块**不做 DNS 解析**。域名解析到内网地址（DNS 重绑定）不在防护范围内；
//! 对常量域名（百度系主机）之外的可疑域名，应在上层另行约束。

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::error::TiebaError;

/// 校验一个待请求的 URL 是否允许发起 HTTP 请求。
///
/// 规则：
/// - 只允许 `http` / `https` 协议；
/// - URL 中带用户名或密码的拒绝；
/// - 主机为域名时：拒绝没有点的单标签名（`intranet`、`printer`，Windows 会经搜索后缀 /
///   LLMNR / NetBIOS 解析到内网主机）以及私有用途域名（`localhost`、`*.local`、`*.internal`、
///   `*.lan`、`*.home`、`*.home.arpa` 等，大小写不敏感；带尾点的 `localhost.` 等价于
///   不带尾点，比较前先去掉）；
/// - 主机为 IPv4 时：拒绝环回、私有、链路本地、未指定、广播、组播、文档用网段，
///   以及 `0.0.0.0/8`、`100.64.0.0/10`（运营商 NAT）、`198.18.0.0/15`（基准测试）、
///   `240.0.0.0/4`（保留段）；
/// - 主机为 IPv6 时：拒绝环回、未指定、组播、链路本地 `fe80::/10`、唯一本地 `fc00::/7`；
///   IPv4 映射地址按 IPv4 规则再判一遍；
/// - NAT64（`64:ff9b::/96`）与 6to4（`2002::/16`）地址里嵌着的 IPv4 地址同样按 IPv4 规则判一遍。
///
/// **不做 DNS 解析**：域名最终解析到内网地址（DNS 重绑定）不在防护范围内。
/// 错误信息只携带拒绝原因，不回显原始 URL，避免 URL 中可能出现的凭据进入日志。
pub fn validate_url(raw: &str) -> Result<url::Url, TiebaError> {
    let url = url::Url::parse(raw).map_err(|_| TiebaError::InvalidUrl(reason("无法解析")))?;

    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(TiebaError::InvalidUrl(reason("协议必须为 http/https")));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(TiebaError::InvalidUrl(reason("不允许携带用户名或密码")));
    }

    match url.host() {
        Some(url::Host::Domain(domain)) => {
            // DNS 里 `localhost.` 与 `localhost` 是同一个名字，尾点要去掉再比
            let domain = domain.trim_end_matches('.').to_ascii_lowercase();
            if domain.is_empty() {
                return Err(TiebaError::InvalidUrl(reason("缺少主机")));
            }
            check_domain(&domain)?;
        }
        Some(url::Host::Ipv4(ip)) => check_ipv4(ip)?,
        Some(url::Host::Ipv6(ip)) => check_ipv6(ip)?,
        None => return Err(TiebaError::InvalidUrl(reason("缺少主机"))),
    }
    Ok(url)
}

/// 只在私有网络里使用的域名：`localhost`、mDNS 的 `.local`、ICANN 保留的 `.internal` /
/// `.home.arpa` / `.test`，以及家庭、公司内网的常见命名。
const PRIVATE_DOMAINS: [&str; 10] = [
    "localhost",
    "local",
    "localdomain",
    "internal",
    "lan",
    "home",
    "home.arpa",
    "corp",
    "intranet",
    "test",
];

/// 域名主机是否不应请求：没有点的单标签名（公网主机名不会没有点），或私有用途域名。
fn is_private_domain(domain: &str) -> bool {
    !domain.contains('.')
        || PRIVATE_DOMAINS
            .iter()
            .any(|name| domain == *name || domain.ends_with(&format!(".{name}")))
}

fn check_domain(domain: &str) -> Result<(), TiebaError> {
    if is_private_domain(domain) {
        return Err(TiebaError::InvalidUrl(reason("不允许请求本地域名")));
    }
    Ok(())
}

fn reason(text: &str) -> String {
    text.to_owned()
}

/// 检查 IPv4 是否属于被拒绝的地址段。
fn check_ipv4(ip: Ipv4Addr) -> Result<(), TiebaError> {
    let octets = ip.octets();
    let rejected = ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || octets[0] == 0 // 0.0.0.0/8（"this network"，含 is_unspecified 的单点）
        || in_net(ip, [100, 64, 0, 0], 10) // 运营商级 NAT（RFC 6598）
        || in_net(ip, [198, 18, 0, 0], 15) // 网络设备基准测试（RFC 2544）
        || octets[0] >= 240; // 240.0.0.0/4 保留段（is_broadcast 的 255.255.255.255 也在其中）
    if rejected {
        return Err(TiebaError::InvalidUrl(reason("不允许请求内网或保留地址")));
    }
    Ok(())
}

/// 检查 IPv6 是否属于被拒绝的地址段；IPv4 映射地址按 IPv4 规则再判一遍。
fn check_ipv6(ip: Ipv6Addr) -> Result<(), TiebaError> {
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return check_ipv4(mapped);
    }
    let octets = ip.octets();
    let rejected = ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        // fe80::/10 链路本地：高 10 位为 1111 1110 10
        || (octets[0] == 0xfe && (octets[1] & 0xc0) == 0x80)
        // fc00::/7 唯一本地地址：高 7 位为 1111 110
        || (octets[0] & 0xfe) == 0xfc;
    if rejected {
        return Err(TiebaError::InvalidUrl(reason("不允许请求内网或保留地址")));
    }
    // 转换地址里嵌着的 IPv4（NAT64 在末尾 32 位，6to4 在第 2..6 字节）同样要查
    let embedded = match octets {
        // 64:ff9b::/96（RFC 6052 已知前缀）：末尾 32 位
        [0x00, 0x64, 0xff, 0x9b, 0, 0, 0, 0, 0, 0, 0, 0, a, b, c, d] => Some([a, b, c, d]),
        // 2002::/16（6to4，RFC 7526 已弃用）：第 2..6 字节
        [0x20, 0x02, a, b, c, d, ..] => Some([a, b, c, d]),
        _ => None,
    };
    if let Some(v4) = embedded {
        check_ipv4(Ipv4Addr::from(v4))?;
    }
    Ok(())
}

/// 判断 `ip` 是否落在 `net/prefix` 网段内。
fn in_net(ip: Ipv4Addr, net: [u8; 4], prefix: u8) -> bool {
    let shift = 32 - u32::from(prefix);
    let net_u32 = (u32::from(net[0]) << 24)
        | (u32::from(net[1]) << 16)
        | (u32::from(net[2]) << 8)
        | u32::from(net[3]);
    (u32::from(ip) >> shift) == (net_u32 >> shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(raw: &str) {
        assert!(validate_url(raw).is_ok(), "应放行: {raw}");
    }

    fn rejected(raw: &str) {
        let err = validate_url(raw).expect_err("应拒绝");
        assert!(
            matches!(err, TiebaError::InvalidUrl(_)),
            "{raw} 应为 InvalidUrl，实际 {err}"
        );
    }

    #[test]
    fn 正常地址放行() {
        ok("https://imgsrc.baidu.com/forum/pic/item/abc.jpg");
        ok("http://tiebac.baidu.com/c/s/login");
        ok("https://tieba.baidu.com/mo/q/search/thread?word=x");
        ok("https://8.8.8.8/dns-query");
        ok("https://[2606:4700::6810:85e5]/");
    }

    #[test]
    fn 协议与凭据被拒() {
        rejected("ftp://x");
        rejected("javascript:alert(1)");
        rejected("file:///c:/windows");
        rejected("https://user:pass@tieba.baidu.com/x");
        rejected("https://u@tieba.baidu.com/x");
    }

    #[test]
    fn 本地域名被拒() {
        rejected("http://localhost/x");
        rejected("http://LOCALHOST/x");
        rejected("http://a.localhost/x");
        rejected("http://foo.local/x");
        rejected("http://FOO.LOCAL/x");
    }

    #[test]
    fn 无点主机名与私有用途域名被拒() {
        // 单标签名会被 Windows 解析到内网主机
        rejected("http://intranet/x");
        rejected("http://printer/");
        rejected("http://COM/");
        // 私有用途后缀
        for host in [
            "a.internal",
            "nas.lan",
            "a.home",
            "a.home.arpa",
            "home.arpa",
            "router.corp",
            "a.intranet",
            "a.localdomain",
            "a.test",
            "xn--55qx5d.local", // IDNA 形式同样命中 .local
        ] {
            rejected(&format!("http://{host}/x"));
        }
    }

    #[test]
    fn ipv4的各种进制写法都被拒() {
        // url crate 会把十六进制 / 八进制 / 缺段 / 十进制写法规范成 IPv4
        rejected("http://0x7f.1/");
        rejected("http://0177.0.0.1/");
        rejected("http://127.1/");
        rejected("http://0x7f000001/");
        rejected("http://127.0.0.1./");
        rejected("http://0xA9.0xFE.0xA9.0xFE/"); // 169.254.169.254 元数据地址
    }

    #[test]
    fn 带zone的ipv6与空主机被拒() {
        rejected("http://[fe80::1%eth0]/");
        rejected("http:///x");
        rejected("https:///");
        rejected("http:///");
    }

    #[test]
    fn ipv4内网与保留段被拒() {
        rejected("http://127.0.0.1/");
        rejected("http://10.1.2.3/");
        rejected("http://172.16.0.1/");
        rejected("http://172.31.255.255/");
        rejected("http://192.168.1.1/");
        rejected("http://169.254.169.254/");
        rejected("http://224.0.0.1/");
        rejected("http://0.0.0.0/");
        rejected("http://0.1.2.3/"); // 0.0.0.0/8 其余部分
        rejected("http://255.255.255.255/");
        rejected("http://240.0.0.1/");
        rejected("http://100.64.0.1/");
        rejected("http://198.18.0.1/");
        rejected("http://192.0.2.1/"); // 文档用网段
    }

    #[test]
    fn ipv6内网与保留段被拒() {
        rejected("http://[::1]/");
        rejected("http://[::]/");
        rejected("http://[fe80::1]/");
        rejected("http://[febf::1]/"); // fe80::/10 上界
        rejected("http://[fc00::1]/");
        rejected("http://[fd12:3456::1]/");
        rejected("http://[ff02::1]/"); // 组播
    }

    #[test]
    fn ipv4映射地址按ipv4规则判() {
        rejected("http://[::ffff:127.0.0.1]/");
        rejected("http://[::ffff:192.168.0.1]/");
        // 非映射段（如 64:ff9b:: 转换前缀）不做映射处理，公网地址放行
        ok("https://[::ffff:8.8.8.8]/");
    }

    #[test]
    fn 转换地址里嵌着的内网ipv4被拒() {
        // 64:ff9b::192.168.1.1 / 64:ff9b::7f00:1（NAT64）
        rejected("http://[64:ff9b::c0a8:101]/");
        rejected("http://[64:ff9b::7f00:1]/");
        // 2002:c0a8:101::（6to4）
        rejected("http://[2002:c0a8:0101::]/");
        rejected("http://[2002:7f00:0001::]/");
        // 嵌着公网地址的转换地址放行
        ok("http://[64:ff9b::808:808]/");
        ok("http://[2002:0808:0808::]/");
        // 64:ff9b::/96 之外的同前缀长地址（如 64:ff9b:1::/48）不按 NAT64 处理
        ok("http://[64:ff9b:1::c0a8:101]/");
    }

    #[test]
    fn 带尾点的本地域名被拒() {
        // DNS 里 `localhost.` 与 `localhost` 是同一个名字
        rejected("http://localhost./x");
        rejected("http://LOCALHOST./x");
        rejected("http://localhost../x");
        rejected("http://a.localhost./x");
        rejected("http://x.local./");
        // 只有尾点的空主机
        rejected("http://./x");
        // 公网域名带尾点正常放行
        ok("https://tieba.baidu.com./x");
    }

    #[test]
    fn 十进制整数主机规范成ipv4后判() {
        // url crate 会把纯数字主机规范成 IPv4：2130706433 = 127.0.0.1
        rejected("http://2130706433/");
        ok("http://134744072/"); // 8.8.8.8 的十进制形式，公网
    }

    #[test]
    fn 无法解析的串被拒() {
        rejected("不是url");
    }

    #[test]
    fn 错误信息不回显原始url() {
        let raw = "https://user:SECRET@tieba.baidu.com/x";
        let err = validate_url(raw).expect_err("应拒绝");
        assert!(!err.to_string().contains("SECRET"));
    }
}
