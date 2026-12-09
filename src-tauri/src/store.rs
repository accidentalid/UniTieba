//! 凭据持久化。
//!
//! 默认使用 Windows 凭据管理器（[`KeyringStore`]）；开发联调可通过环境变量
//! `UNITIEBA_BDUSS_FILE` 指向一个只读的 BDUSS 文件（[`FileStore`]，仅调试构建生效）。
//! 测试只用 [`MemoryStore`] 与 [`FileStore`]，绝不触碰真实凭据管理器。

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::json;

use crate::error::TiebaError;
use crate::session::Credentials;

/// 凭据存储的统一接口。
pub trait CredentialStore: Send + Sync {
    /// 读取凭据；没有凭据时返回 `Ok(None)`，读取失败时返回错误。
    fn load(&self) -> Result<Option<Credentials>, TiebaError>;
    /// 保存凭据。
    fn save(&self, creds: &Credentials) -> Result<(), TiebaError>;
    /// 清除凭据。
    fn clear(&self) -> Result<(), TiebaError>;
}

/// Windows 凭据管理器实现（keyring crate 4.x 的 v1 兼容接口）。
///
/// service 名固定 `UniTieba`、用户名固定 `default`，内容为 JSON 形式的
/// `{"bduss": …, "stoken": …}`。Windows 单条凭据约 2560 字节上限，
/// 而 BDUSS(192) + STOKEN(32) 远小于此。
pub struct KeyringStore;

impl KeyringStore {
    /// Windows 凭据管理器里的 service 名。
    const SERVICE: &str = "UniTieba";
    /// 固定的用户名（本应用只有一个账号槽位）。
    const USER: &str = "default";

    fn entry() -> Result<keyring::v1::Entry, TiebaError> {
        keyring::v1::Entry::new(Self::SERVICE, Self::USER)
            .map_err(|err| TiebaError::Storage(format!("打开凭据管理器失败: {err}")))
    }

    fn serialize(creds: &Credentials) -> Result<String, TiebaError> {
        serde_json::to_string(&json!({ "bduss": creds.bduss(), "stoken": creds.stoken() }))
            .map_err(|err| TiebaError::Storage(format!("凭据序列化失败: {err}")))
    }

    /// 存进去的内容可能被外部改动：JSON 解析失败、缺字段、格式不合法都算存储损坏。
    /// 错误信息是固定文案，不回显内容。
    fn deserialize(raw: &str) -> Result<Credentials, TiebaError> {
        let parsed = (|| -> Option<Credentials> {
            let value: serde_json::Value = serde_json::from_str(raw).ok()?;
            Credentials::new(
                value.get("bduss")?.as_str()?.to_owned(),
                value
                    .get("stoken")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
            )
            .ok()
        })();
        parsed.ok_or_else(|| TiebaError::Storage("凭据内容格式不正确".to_owned()))
    }
}

static KEYRING_LOCK: Mutex<()> = Mutex::new(());

impl CredentialStore for KeyringStore {
    fn load(&self) -> Result<Option<Credentials>, TiebaError> {
        let _guard = KEYRING_LOCK.lock().ok();
        let raw = match Self::entry()?.get_password() {
            Ok(raw) => raw,
            Err(keyring::v1::Error::NoEntry) => return Ok(None),
            Err(err) => return Err(TiebaError::Storage(format!("读取凭据失败: {err}"))),
        };
        Self::deserialize(&raw).map(Some)
    }

    fn save(&self, creds: &Credentials) -> Result<(), TiebaError> {
        let _guard = KEYRING_LOCK.lock().ok();
        let encoded = Self::serialize(creds)?;
        Self::entry()?
            .set_password(&encoded)
            .map_err(|err| TiebaError::Storage(format!("保存凭据失败: {err}")))
    }

    fn clear(&self) -> Result<(), TiebaError> {
        let _guard = KEYRING_LOCK.lock().ok();
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
            Err(err) => Err(TiebaError::Storage(format!("清除凭据失败: {err}"))),
        }
    }
}

/// 只读的 BDUSS 文件存储，开发联调用（环境变量 `UNITIEBA_BDUSS_FILE`）。
///
/// 文件内容为一行 BDUSS（读取时去掉 BOM、trim、忽略空行，取第一个非空行）；
/// 不支持保存与清除。
pub struct FileStore(pub PathBuf);

impl CredentialStore for FileStore {
    fn load(&self) -> Result<Option<Credentials>, TiebaError> {
        let raw = match std::fs::read_to_string(&self.0) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => {
                return Err(TiebaError::Storage(format!(
                    "读取凭据文件失败: {}",
                    err.kind()
                )));
            }
        };
        // PowerShell 5.1 / 记事本存出的 UTF-8 带 BOM，`str::trim` 去不掉它
        let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let bduss = text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned);
        bduss
            .map(|bduss| Credentials::new(bduss, None))
            .transpose()
            .map_err(|_| TiebaError::Storage("凭据文件内容不是合法的 BDUSS".to_owned()))
    }

    fn save(&self, _creds: &Credentials) -> Result<(), TiebaError> {
        Err(TiebaError::Storage(
            "FileStore 是只读存储，不支持保存".to_owned(),
        ))
    }

    fn clear(&self) -> Result<(), TiebaError> {
        Err(TiebaError::Storage(
            "FileStore 是只读存储，不支持清除".to_owned(),
        ))
    }
}

/// 内存存储，仅测试用。
#[derive(Default)]
pub struct MemoryStore(Mutex<Option<Credentials>>);

impl CredentialStore for MemoryStore {
    fn load(&self) -> Result<Option<Credentials>, TiebaError> {
        let guard = self
            .0
            .lock()
            .map_err(|_| TiebaError::Storage("MemoryStore 锁中毒".to_owned()))?;
        Ok(guard.clone())
    }

    fn save(&self, creds: &Credentials) -> Result<(), TiebaError> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| TiebaError::Storage("MemoryStore 锁中毒".to_owned()))?;
        *guard = Some(creds.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), TiebaError> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| TiebaError::Storage("MemoryStore 锁中毒".to_owned()))?;
        *guard = None;
        Ok(())
    }
}

/// 选择默认凭据存储：调试构建下环境变量 `UNITIEBA_BDUSS_FILE` 有值时用 [`FileStore`]，
/// 否则用 [`KeyringStore`]。只读文件只是开发联调通道，正式版一律走凭据管理器。
pub fn default_store() -> Box<dyn CredentialStore> {
    if cfg!(debug_assertions)
        && let Ok(path) = std::env::var("UNITIEBA_BDUSS_FILE")
        && !path.trim().is_empty()
    {
        return Box::new(FileStore(PathBuf::from(path)));
    }
    Box::new(KeyringStore)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;

    #[test]
    fn memory_store存取与清除() {
        let store = MemoryStore::default();
        assert!(store.load().unwrap().is_none());
        store.save(&fake_creds()).unwrap();
        assert_eq!(store.load().unwrap(), Some(fake_creds()));
        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn keyring凭据json往返() {
        let raw = KeyringStore::serialize(&fake_creds()).unwrap();
        assert!(!raw.contains('\n'));
        assert_eq!(KeyringStore::deserialize(&raw).unwrap(), fake_creds());
        // stoken 缺失时反序列化为 None
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let without_stoken = serde_json::to_string(&json!({ "bduss": value["bduss"] })).unwrap();
        let creds = KeyringStore::deserialize(&without_stoken).unwrap();
        assert_eq!(creds.stoken(), None);
        assert_eq!(creds.bduss(), "FAKE_BDUSS_FOR_TEST");
    }

    #[test]
    fn keyring内容损坏是存储错误() {
        for bad in [
            "{}",
            "not-json",
            r#"{"bduss": 123}"#,
            r#"{"bduss": "abc def ghijklmnop"}"#,
        ] {
            let err = KeyringStore::deserialize(bad).unwrap_err();
            assert!(matches!(err, TiebaError::Storage(_)), "{bad} 实际 {err}");
            // 错误文本是固定文案，不回显内容
            assert_eq!(err.kind(), "storage");
            assert!(!err.to_string().contains("abc def"), "实际 {err}");
        }
    }

    /// 在临时目录下创建带序号的独立文件路径，避免并行测试互相覆盖。
    fn temp_file(tag: &str) -> PathBuf {
        let unique = format!(
            "unitieba-store-test-{}-{}-{}.txt",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("系统时钟早于 Unix 纪元")
                .as_nanos()
        );
        std::env::temp_dir().join(unique)
    }

    #[test]
    fn file_store读取首行bduss() {
        let path = temp_file("read");
        std::fs::write(&path, "\n  FAKE_BDUSS_FOR_TEST  \n\n").expect("写临时文件");
        let creds = FileStore(path.clone()).load().unwrap();
        assert_eq!(
            creds,
            Some(Credentials::new("FAKE_BDUSS_FOR_TEST".to_owned(), None).expect("合法测试凭据"))
        );
        std::fs::remove_file(&path).expect("清理临时文件");
    }

    #[test]
    fn file_store去掉bom与crlf() {
        let path = temp_file("bom");
        // PowerShell 5.1 的 Out-File -Encoding UTF8：BOM + CRLF
        std::fs::write(&path, "\u{feff}FAKE_BDUSS_FOR_TEST\r\n").expect("写临时文件");
        let creds = FileStore(path.clone()).load().unwrap();
        assert_eq!(
            creds.map(|c| c.bduss().to_owned()),
            Some("FAKE_BDUSS_FOR_TEST".to_owned())
        );
        std::fs::remove_file(&path).expect("清理临时文件");
    }

    #[test]
    fn file_store空文件与缺失文件() {
        let path = temp_file("empty");
        std::fs::write(&path, "  \n\t\n").expect("写临时文件");
        assert!(FileStore(path.clone()).load().unwrap().is_none());
        std::fs::remove_file(&path).expect("清理临时文件");
        assert!(FileStore(temp_file("missing")).load().unwrap().is_none());
    }

    #[test]
    fn file_store只读() {
        let path = temp_file("ro");
        let store = FileStore(path.clone());
        let err = store.save(&fake_creds()).unwrap_err();
        assert!(matches!(err, TiebaError::Storage(_)), "实际 {err}");
        assert!(!err.to_string().contains("FAKE"));
        assert!(store.clear().is_err());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn 存储里的非法凭据被拒绝且不回显内容() {
        // 被外部改坏的凭据（含空白 / 分隔符）读回时拒绝，错误信息不带内容
        let path = temp_file("bad");
        std::fs::write(&path, "abc def ghijklmnop\n").expect("写临时文件");
        let err = FileStore(path.clone()).load().unwrap_err();
        assert!(matches!(err, TiebaError::Storage(_)), "实际 {err}");
        assert!(!err.to_string().contains("abc def"), "实际 {err}");
        std::fs::remove_file(&path).expect("清理临时文件");
    }
}
