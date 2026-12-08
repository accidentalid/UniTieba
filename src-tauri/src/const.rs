//! 贴吧客户端协议常量。
//!
//! 取值对照 aiotieba `const.py` 与 `helper/crypto/const.py`（The Unlicense）。

/// 客户端（App）通道主机名。
pub const APP_BASE_HOST: &str = "tiebac.baidu.com";

/// 网页端主机名。
pub const WEB_BASE_HOST: &str = "tieba.baidu.com";

/// 百度账号登录域主机名（扫码登录）。
pub const PASSPORT_HOST: &str = "passport.baidu.com";

/// 最新客户端版本号，大部分接口使用。
pub const LATEST_VERSION: &str = "22.15.1.0";

/// 旧版客户端版本号，依赖旧版响应格式的接口（get_threads 等）必须使用，
/// 否则部分吧会返回 KV 灰度格式。
pub const LEGACY_VERSION: &str = "12.64.1.1";

/// App 表单通道的签名盐。
pub const APP_SALT: &str = "tiebaclient!!!";

/// hybrid / pc 通道的签名盐（对照 aiotieba `helper/crypto/const.py`）。
pub const PC_SALT: &str = "36770b1f34c9bbf2e7d1a99d2b82fa9e";

/// 客户端类型：Android（CommonReq._client_type）。
pub const CLIENT_TYPE_ANDROID: i32 = 2;

/// 客户端类型：PC（hybrid / pc 通道请求参数 `_client_type`）。
pub const CLIENT_TYPE_PC: i32 = 20;

/// 请求 UA，诚实标识本项目（名 + crate 版本号），不伪装成官方客户端。
pub const USER_AGENT: &str = concat!("unitieba/", env!("CARGO_PKG_VERSION"));
