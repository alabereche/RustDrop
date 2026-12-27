use crate::session;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const VERSION_CHECK_URL: &str =
    "https://raw.githubusercontent.com/alabereche/RustDrop/main/version.json";

#[derive(Debug, Clone, Deserialize)]
struct RemoteVersionManifest {
    pub version: String,
    #[serde(default)]
    pub notes_ar: String,
    #[serde(default)]
    pub windows_setup_url: String,
    #[serde(default)]
    pub windows_portable_url: String,
    #[serde(default)]
    pub android_apk_url: String,
    #[serde(default)]
    pub repo_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub notes_ar: String,
    pub download_url: String,
    pub secondary_url: String,
    pub repo_url: String,
}

/// Parse a semantic version string such as `"1.5.0"` or `"v1.4.1-beta"` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

fn validate_https_url(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with("https://") && !t.chars().any(|c| c.is_control()) {
        t.to_string()
    } else {
        String::new()
    }
}

pub async fn check_for_update(
    current_version: &str,
    platform: &str,
) -> Result<UpdateCheckResult, String> {
    let resp = session::stream_client()
        .get(VERSION_CHECK_URL)
        .header("User-Agent", "RustDrop-Updater/1.5")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("تعذّر الاتصال بخادم التحديث: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("فشل فحص التحديث (HTTP {})", resp.status().as_u16()));
    }

    let manifest: RemoteVersionManifest = resp
        .json()
        .await
        .map_err(|e| format!("ملف الإصدار غير صالح: {e}"))?;

    let is_android = platform.eq_ignore_ascii_case("android");
    let primary = if is_android {
        validate_https_url(&manifest.android_apk_url)
    } else {
        validate_https_url(&manifest.windows_setup_url)
    };
    let secondary = if is_android {
        String::new()
    } else {
        validate_https_url(&manifest.windows_portable_url)
    };

    Ok(UpdateCheckResult {
        current_version: current_version.trim().to_string(),
        latest_version: manifest.version.trim().to_string(),
        update_available: is_newer_version(current_version, &manifest.version),
        notes_ar: manifest.notes_ar,
        download_url: primary,
        secondary_url: secondary,
        repo_url: validate_https_url(&manifest.repo_url),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_semver_accurately() {
        assert_eq!(parse_semver("v1.5.0"), Some((1, 5, 0)));
        assert_eq!(parse_semver("1.4.1-rc1"), Some((1, 4, 1)));
        assert_eq!(parse_semver("2.0"), Some((2, 0, 0)));
        assert_eq!(parse_semver("invalid"), None);

        assert!(is_newer_version("1.4.1", "1.5.0"));
        assert!(is_newer_version("v1.4.9", "1.10.0"));
        assert!(!is_newer_version("1.5.0", "1.5.0"));
        assert!(!is_newer_version("1.5.1", "1.5.0"));
    }

    #[test]
    fn rejects_non_https_update_urls() {
        assert_eq!(validate_https_url("http://evil.example/a.exe"), "");
        assert_eq!(validate_https_url("javascript:alert(1)"), "");
        assert_eq!(
            validate_https_url("https://github.com/alabereche/RustDrop"),
            "https://github.com/alabereche/RustDrop"
        );
    }
}
