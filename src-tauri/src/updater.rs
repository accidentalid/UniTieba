//! 应用更新检查：通过 GitHub Releases API 查询正式版 / 预览版，并比较语义化版本号。

use std::cmp::Ordering;
use std::time::Duration;

use reqwest::header::{ACCEPT, HeaderMap, HeaderName, HeaderValue, USER_AGENT};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::TiebaError;
use crate::net;

pub const PROJECT_REPO_URL: &str = "https://github.com/accidentalid/UniTieba";
pub const PROJECT_RELEASES_URL: &str = "https://github.com/accidentalid/UniTieba/releases";
const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/accidentalid/UniTieba/releases?per_page=20";
const MAX_REDIRECTS: usize = 5;
const MAX_NOTES_CHARS: usize = 1600;

/// 当前编译写入的版本 Tag（CI / Tag 构建为 `v0.1.0-pre.1` 等；未打精确 Tag 时回落为 `v<pkg_version>`）。
pub fn current_tag() -> &'static str {
    option_env!("UNITIEBA_BUILD_TAG")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")))
}

/// 不带 `v` 前缀的当前版本字符串，供诊断摘要展示。
pub fn current_version_bare() -> &'static str {
    current_tag().trim_start_matches(['v', 'V'])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum UpdateChannel {
    /// 仅正式版（GitHub Release 中 `prerelease == false`）。
    Stable,
    /// 包含预览版（允许 Pre-release，若已有更高正式版也一并提示）。
    Prerelease,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppAboutMeta {
    pub version: String,
    pub is_prerelease_build: bool,
    pub repo_url: String,
    pub releases_url: String,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub channel: UpdateChannel,
    pub has_update: bool,
    pub latest_version: Option<String>,
    pub release_name: Option<String>,
    pub is_prerelease: bool,
    pub published_at: Option<String>,
    pub notes: String,
    pub release_url: String,
    pub download_url: Option<String>,
    /// 当选择正式版且尚无正式版发布时，附带最新预览版版本号供界面提示。
    pub latest_prerelease_version: Option<String>,
}

pub fn about_meta() -> AppAboutMeta {
    let ver = current_tag();
    let is_pre = SemVer::parse(ver).is_some_and(|v| !v.pre.is_empty());
    AppAboutMeta {
        version: ver.to_owned(),
        is_prerelease_build: is_pre,
        repo_url: PROJECT_REPO_URL.to_owned(),
        releases_url: PROJECT_RELEASES_URL.to_owned(),
    }
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    #[serde(default)]
    tag_name: String,
    name: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PreIdent {
    Num(u64),
    Str(String),
}

impl Ord for PreIdent {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Num(a), Self::Num(b)) => a.cmp(b),
            (Self::Num(_), Self::Str(_)) => Ordering::Less,
            (Self::Str(_), Self::Num(_)) => Ordering::Greater,
            (Self::Str(a), Self::Str(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for PreIdent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreIdent>,
}

impl SemVer {
    fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        if trimmed.is_empty() {
            return None;
        }
        // 忽略 `+build` 元数据
        let without_build = trimmed.split('+').next()?.trim();
        let (core, pre_raw) = match without_build.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (without_build, None),
        };
        let mut nums = core.split('.');
        let major = nums.next()?.parse::<u64>().ok()?;
        let minor = nums.next()?.parse::<u64>().ok()?;
        let patch = match nums.next() {
            Some(p) => p.parse::<u64>().ok()?,
            None => 0,
        };
        if nums.next().is_some() {
            return None;
        }
        let pre = match pre_raw {
            Some(p) if !p.is_empty() => p
                .split('.')
                .filter(|seg| !seg.is_empty())
                .map(|seg| match seg.parse::<u64>() {
                    Ok(n) => PreIdent::Num(n),
                    Err(_) => PreIdent::Str(seg.to_ascii_lowercase()),
                })
                .collect(),
            Some(_) => return None,
            None => Vec::new(),
        };
        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 从 GitHub Releases API 响应中按通道筛选最新版本并计算更新结果（纯函数）。
fn select_release_update(
    current_version: &str,
    channel: UpdateChannel,
    raw_json: &str,
) -> Result<UpdateCheckResult, TiebaError> {
    let releases: Vec<GhRelease> = serde_json::from_str(raw_json)
        .map_err(|err| TiebaError::Decode(format!("解析 GitHub 版本列表失败: {err}")))?;

    let current_ver = SemVer::parse(current_version);
    let mut parsed: Vec<(SemVer, &GhRelease)> = releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| SemVer::parse(&r.tag_name).map(|v| (v, r)))
        .collect();
    parsed.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.published_at.cmp(&a.1.published_at))
    });

    let latest_prerelease_version = parsed
        .iter()
        .find(|(_, r)| r.prerelease)
        .map(|(_, r)| r.tag_name.clone());

    let selected = parsed.into_iter().find(|(_, r)| match channel {
        UpdateChannel::Stable => !r.prerelease,
        UpdateChannel::Prerelease => true,
    });

    let Some((candidate_ver, release)) = selected else {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_owned(),
            channel,
            has_update: false,
            latest_version: None,
            release_name: None,
            is_prerelease: false,
            published_at: None,
            notes: String::new(),
            release_url: PROJECT_RELEASES_URL.to_owned(),
            download_url: None,
            latest_prerelease_version,
        });
    };

    let has_update = match &current_ver {
        Some(cur) => candidate_ver > *cur,
        None => release.tag_name != current_version,
    };

    let release_url = net::validate_url(&release.html_url)
        .map(|u| u.into())
        .unwrap_or_else(|_| PROJECT_RELEASES_URL.to_owned());
    let download_url = pick_installer_asset(
        &release.assets,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    let release_name = release
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let notes = trim_notes(release.body.as_deref().unwrap_or_default());

    Ok(UpdateCheckResult {
        current_version: current_version.to_owned(),
        channel,
        has_update,
        latest_version: Some(release.tag_name.clone()),
        release_name,
        is_prerelease: release.prerelease,
        published_at: release.published_at.clone(),
        notes,
        release_url,
        download_url,
        latest_prerelease_version,
    })
}

/// 使用 Tauri 的平台和架构后缀。找不到兼容的包时只展示版本页。
fn pick_installer_asset(assets: &[GhAsset], os: &str, arch: &str) -> Option<String> {
    let suffixes: &[&str] = match (os, arch) {
        ("windows", "x86_64") => &["_x64-setup.exe", "_x64.exe", "_x64_en-us.msi", "_x64.msi"],
        ("macos", "aarch64") => &["_aarch64.dmg", "_arm64.dmg", "_universal.dmg"],
        ("macos", "x86_64") => &["_x64.dmg", "_x86_64.dmg", "_universal.dmg"],
        ("linux", "x86_64") => &["_amd64.appimage", "_x86_64.appimage", "_amd64.deb"],
        _ => return None,
    };
    suffixes.iter().find_map(|suffix| {
        assets
            .iter()
            .filter(|a| a.name.to_ascii_lowercase().ends_with(suffix))
            .find_map(|a| {
                net::validate_url(&a.browser_download_url)
                    .ok()
                    .map(Into::into)
            })
    })
}

fn trim_notes(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut out: String = trimmed.chars().take(MAX_NOTES_CHARS).collect();
    if trimmed.chars().nth(MAX_NOTES_CHARS).is_some() {
        out.push('…');
    }
    out
}

/// 向 GitHub Releases 查询指定通道的最新版本。
pub async fn check_update(channel: UpdateChannel) -> Result<UpdateCheckResult, TiebaError> {
    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        HeaderValue::from_static(concat!("UniTieba/", env!("CARGO_PKG_VERSION"))),
    );
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/vnd.github+json"),
    );
    headers.insert(
        HeaderName::from_static("x-github-api-version"),
        HeaderValue::from_static("2022-11-28"),
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .default_headers(headers)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= MAX_REDIRECTS {
                return attempt.stop();
            }
            let url = attempt.url();
            if url.scheme() != "https" || net::validate_url(url.as_str()).is_err() {
                return attempt.stop();
            }
            let host = url.host_str().unwrap_or_default();
            if host == "api.github.com" || host == "github.com" || host.ends_with(".github.com") {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()?;

    let resp = client.get(GITHUB_RELEASES_API).send().await?;

    let status = resp.status();
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(TiebaError::Api {
            code: status.as_u16() as i64,
            message: "GitHub API 请求频率受限，请稍后再试或前往 Release 页面查看".to_owned(),
        });
    }
    if !status.is_success() {
        return Err(TiebaError::Api {
            code: status.as_u16() as i64,
            message: format!("GitHub 返回异常状态码 HTTP {}", status.as_u16()),
        });
    }

    let body = resp.text().await?;

    select_release_update(current_tag(), channel, &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 两个通道都能从最后一个测试版升级到首个正式版() {
        let raw = json!([
            {
                "tag_name": "v0.1.1-beta.3",
                "name": "UniTieba v0.1.1-beta.3",
                "prerelease": true,
                "draft": false,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.1-beta.3",
                "assets": []
            },
            {
                "tag_name": "v1.0.0",
                "name": "UniTieba v1.0.0",
                "prerelease": false,
                "draft": false,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v1.0.0",
                "assets": [{
                    "name": "UniTieba_1.0.0_x64-setup.exe",
                    "browser_download_url": "https://github.com/accidentalid/UniTieba/releases/download/v1.0.0/UniTieba_1.0.0_x64-setup.exe"
                }]
            }
        ])
        .to_string();
        for channel in [UpdateChannel::Stable, UpdateChannel::Prerelease] {
            let update = select_release_update("v0.1.1-beta.3", channel, &raw).unwrap();
            assert!(update.has_update);
            assert_eq!(update.latest_version.as_deref(), Some("v1.0.0"));
            assert!(!update.is_prerelease);
            assert_eq!(
                update.download_url.is_some(),
                cfg!(all(windows, target_arch = "x86_64"))
            );
            let current = select_release_update("v1.0.0", channel, &raw).unwrap();
            assert!(!current.has_update);
        }
    }

    #[test]
    fn 语义版本排序正确区分预发布与数字段() {
        let order = [
            "v0.1.0-alpha.1",
            "v0.1.0-beta.1",
            "v0.1.0-pre.1",
            "v0.1.0-pre.2",
            "v0.1.0-pre.10",
            "v0.1.0",
            "v0.2.0-pre.1",
            "0.2.0",
        ];
        for pair in order.windows(2) {
            let left = SemVer::parse(pair[0]).unwrap();
            let right = SemVer::parse(pair[1]).unwrap();
            assert!(left < right, "{} should be < {}", pair[0], pair[1]);
        }
        assert_eq!(SemVer::parse("v1.2"), SemVer::parse("1.2.0"));
        assert!(SemVer::parse("not-a-ver").is_none());
    }

    #[test]
    fn 安装包选择匹配当前系统和架构且跳过无效链接() {
        let make = |suffix: &str| GhAsset {
            name: format!("UniTieba_1.1.0_{suffix}"),
            browser_download_url: format!(
                "https://github.com/accidentalid/UniTieba/releases/download/v1.1.0/{suffix}"
            ),
        };
        let mut bad = make("amd64.AppImage");
        bad.browser_download_url = "http://127.0.0.1/bad".into();
        let assets = [
            make("x64_en-US.msi"),
            make("amd64.deb"),
            make("x64.dmg"),
            make("aarch64.dmg"),
            make("x64-setup.exe"),
            bad,
            make("amd64.AppImage"),
        ];
        for (os, arch, expected) in [
            ("windows", "x86_64", 4),
            ("macos", "x86_64", 2),
            ("macos", "aarch64", 3),
            ("linux", "x86_64", 6),
        ] {
            assert_eq!(
                pick_installer_asset(&assets, os, arch).as_deref(),
                Some(assets[expected].browser_download_url.as_str())
            );
        }
        assert_eq!(
            pick_installer_asset(&assets[..6], "linux", "x86_64"),
            Some(assets[1].browser_download_url.clone())
        );
        assert_eq!(pick_installer_asset(&assets[..3], "macos", "aarch64"), None);
        assert_eq!(pick_installer_asset(&assets, "linux", "aarch64"), None);
    }

    #[test]
    fn 预览版通道选最新且优先setup安装包() {
        let raw = json!([
            {
                "tag_name": "v0.1.0-pre.3",
                "name": "Draft",
                "draft": true,
                "prerelease": true,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0-pre.3",
                "assets": []
            },
            {
                "tag_name": "v0.1.0-pre.2",
                "name": "UniTieba v0.1.0-pre.2",
                "draft": false,
                "prerelease": true,
                "published_at": "2026-12-10T01:00:00Z",
                "body": "修复缩略图",
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0-pre.2",
                "assets": [
                    { "name": "UniTieba_0.1.0_x64_en-US.msi", "browser_download_url": "https://github.com/accidentalid/UniTieba/releases/download/v0.1.0-pre.2/a.msi" },
                    { "name": "UniTieba_0.1.0_x64-setup.exe", "browser_download_url": "https://github.com/accidentalid/UniTieba/releases/download/v0.1.0-pre.2/a-setup.exe" }
                ]
            },
            {
                "tag_name": "v0.1.0-pre.1",
                "name": "UniTieba v0.1.0-pre.1",
                "draft": false,
                "prerelease": true,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0-pre.1",
                "assets": []
            }
        ])
        .to_string();

        let res = select_release_update("v0.1.0-pre.1", UpdateChannel::Prerelease, &raw).unwrap();
        assert!(res.has_update);
        assert!(res.is_prerelease);
        assert_eq!(res.latest_version.as_deref(), Some("v0.1.0-pre.2"));
        assert_eq!(
            res.download_url.as_deref(),
            cfg!(all(windows, target_arch = "x86_64")).then_some(
                "https://github.com/accidentalid/UniTieba/releases/download/v0.1.0-pre.2/a-setup.exe"
            )
        );

        let same = select_release_update("v0.1.0-pre.2", UpdateChannel::Prerelease, &raw).unwrap();
        assert!(!same.has_update);
    }

    #[test]
    fn 正式版通道忽略预发布并给出最新预览提示() {
        let raw = json!([
            {
                "tag_name": "v0.1.0-pre.1",
                "name": "UniTieba v0.1.0-pre.1",
                "draft": false,
                "prerelease": true,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0-pre.1",
                "assets": []
            }
        ])
        .to_string();

        let stable = select_release_update("v0.1.0-pre.1", UpdateChannel::Stable, &raw).unwrap();
        assert!(!stable.has_update);
        assert_eq!(stable.latest_version, None);
        assert_eq!(
            stable.latest_prerelease_version.as_deref(),
            Some("v0.1.0-pre.1")
        );

        let with_stable = json!([
            {
                "tag_name": "v0.1.0-pre.2",
                "draft": false,
                "prerelease": true,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0-pre.2",
                "assets": []
            },
            {
                "tag_name": "v0.1.0",
                "name": "UniTieba v0.1.0",
                "draft": false,
                "prerelease": false,
                "html_url": "https://github.com/accidentalid/UniTieba/releases/tag/v0.1.0",
                "assets": [
                    { "name": "bad-setup.exe", "browser_download_url": "http://127.0.0.1/evil-setup.exe" }
                ]
            }
        ])
        .to_string();
        let res =
            select_release_update("v0.1.0-pre.1", UpdateChannel::Stable, &with_stable).unwrap();
        assert!(res.has_update);
        assert!(!res.is_prerelease);
        assert_eq!(res.latest_version.as_deref(), Some("v0.1.0"));
        assert_eq!(res.download_url, None);
    }
}
