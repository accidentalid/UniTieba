//! 原生窗口和 WebView 在启动时共用同一个界面语言，不改变系统或请求的语言。
use std::sync::LazyLock;

static CHINESE: LazyLock<bool> = LazyLock::new(|| {
    #[cfg(target_os = "linux")]
    if let Ok(value) = std::env::var("LC_ALL")
        && !value.is_empty()
    {
        // 显式 LC_ALL（例如 AppImage 的 C 环境）应优先于桌面 LANGUAGE 列表。
        return is_chinese(&value);
    }
    sys_locale::get_locale().is_some_and(|value| is_chinese(&value))
});

fn is_chinese(locale: &str) -> bool {
    locale
        .trim()
        .split(['-', '_', '.', '@'])
        .next()
        .is_some_and(|language| language.eq_ignore_ascii_case("zh"))
}

pub fn text(zh: &'static str, en: &'static str) -> &'static str {
    if *CHINESE { zh } else { en }
}

// 只注入应用支持的语言，不把原始环境变量拼入脚本。
pub fn init_script() -> &'static str {
    text(
        ";window.__UNITIEBA_LOCALE__ = 'zh';",
        ";window.__UNITIEBA_LOCALE__ = 'en';",
    )
}

#[cfg(test)]
mod tests {
    use super::is_chinese;

    #[test]
    fn selects_ui_language_by_primary_language() {
        for locale in ["zh", "zh-CN", "zh-Hans-SG", "ZH_hant_TW", "zh_HK.UTF-8"] {
            assert!(is_chinese(locale), "{locale}");
        }
        for locale in ["en-CN", "ja-JP", "C", "C.UTF-8", "POSIX", "zho", ""] {
            assert!(!is_chinese(locale), "{locale}");
        }
    }
}
