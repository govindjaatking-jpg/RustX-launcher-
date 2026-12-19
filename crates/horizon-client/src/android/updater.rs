//! GitHub release update detection with browser-only, user-initiated downloads.
//!
//! The launcher never downloads an APK into private storage or invokes Android's
//! package installer. Users review and download releases from GitHub themselves.
use serde_json::Value;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

pub const CURRENT_VERSION: &str = "1.0.2";
pub const REPO: &str = "GoyDevv/Horizon-Android";
const MAX_HTTP_ATTEMPTS: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub changelog: String,
    pub download_url: Option<String>,
    pub asset_name: String,
    pub size_bytes: u64,
    pub expected_sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available(ReleaseInfo),
    Error(String),
    Dismissed,
}

static STATUS: Mutex<Option<UpdateStatus>> = Mutex::new(None);
static CHECKING: AtomicBool = AtomicBool::new(false);

pub fn get_status() -> UpdateStatus {
    STATUS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or(UpdateStatus::Idle)
}

pub fn set_status(new_status: UpdateStatus) {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(new_status);
}

pub fn dismiss() {
    set_status(UpdateStatus::Dismissed);
}

/// Parses version string into numeric tuple (major, minor, patch, build/prerelease).
pub fn parse_version(raw: &str) -> (u32, u32, u32, u32) {
    let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split(&['.', '-', '+'][..]);
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let build = parts.find_map(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch, build)
}

/// Returns true if `remote` is strictly higher than `current`.
pub fn is_newer_version(remote: &str, current: &str) -> bool {
    parse_version(remote) > parse_version(current)
}

/// Returns true for transient HTTP status codes worth retrying with backoff.
pub fn should_retry_http_status(status: u16) -> bool {
    status == 408 || (500..=599).contains(&status)
}

/// Exponential retry delay in milliseconds for 1-based retry attempts, capped at 6.4s.
pub fn retry_backoff_ms(attempt: u32) -> u64 {
    400u64.saturating_mul(1u64 << attempt.min(4))
}

/// Parses `Retry-After` seconds or GitHub's `X-RateLimit-Reset` Unix timestamp.
pub fn parse_retry_after_secs(
    retry_after: Option<&str>,
    rate_limit_reset: Option<&str>,
    now_unix_secs: u64,
) -> Option<u64> {
    if let Some(secs) = retry_after
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
    {
        return Some(secs);
    }
    rate_limit_reset
        .and_then(|s| s.trim().parse::<u64>().ok())
        .and_then(|reset| reset.checked_sub(now_unix_secs))
        .filter(|&n| n > 0)
}

/// Maps an HTTP status code from GitHub Releases into a user-actionable error.
pub fn classify_github_http_error(status: u16, retry_after: Option<&str>) -> String {
    match status {
        403 | 429 => {
            if let Some(secs) = retry_after.map(str::trim).filter(|s| !s.is_empty()) {
                format!("GitHub API rate limit reached. Try again in {secs}s.")
            } else {
                "GitHub API rate limit reached. Try again in a few minutes.".into()
            }
        }
        404 => "No published release found yet.".into(),
        408 => "GitHub Releases request timed out (HTTP 408).".into(),
        500..=599 => format!("GitHub Releases is temporarily unavailable (HTTP {status})."),
        _ => format!("GitHub Releases returned HTTP {status}."),
    }
}

/// Accept only a direct HTTPS APK asset on github.com's release-download path.
fn is_trusted_release_asset(raw: &str) -> bool {
    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none_or(|port| port == 443)
        && url.path().contains("/releases/download/")
        && url.path().to_ascii_lowercase().ends_with(".apk")
}

/// Open the reviewed release asset in the user's browser; no silent install or APK sideload API.
pub fn open_release_download(info: &ReleaseInfo) -> Result<(), String> {
    let url = info
        .download_url
        .as_deref()
        .filter(|url| is_trusted_release_asset(url))
        .ok_or_else(|| "Release does not contain a trusted GitHub APK download link.".to_owned())?;
    #[cfg(target_os = "android")]
    if crate::platform::open_url(url) {
        return Ok(());
    }
    #[cfg(not(target_os = "android"))]
    {
        log::info!("Open release download in a browser: {url}");
        return Ok(());
    }
    #[cfg(target_os = "android")]
    Err("Could not open the GitHub release in a browser.".into())
}

fn extract_expected_sha256(asset_digest: Option<&str>, release_body: &str, asset_name: &str) -> Option<String> {
    let digest = asset_digest
        .map(str::trim)
        .and_then(|s| s.strip_prefix("sha256:").or_else(|| s.strip_prefix("SHA256:")).or(Some(s)))
        .map(str::trim)
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
    if let Some(digest) = digest {
        return Some(digest.to_ascii_lowercase());
    }
    release_body.lines().find_map(|line| {
        if !line.contains(asset_name)
            || !(line.to_ascii_lowercase().contains("sha256")
                || line.to_ascii_lowercase().contains("sha-256"))
        {
            return None;
        }
        line.split(|c: char| !c.is_ascii_alphanumeric())
            .find(|token| token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(str::to_ascii_lowercase)
    })
}

fn extract_retry_after_header(response: &ureq::Response) -> Option<String> {
    parse_retry_after_secs(
        response.header("Retry-After"),
        response.header("X-RateLimit-Reset"),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    )
    .map(|secs| secs.to_string())
}

/// Fetches the latest release from the repository with bounded retries and rate-limit handling.
pub fn check_for_update() -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let mut last_err = String::new();
    let mut response = None;
    for attempt in 0..MAX_HTTP_ATTEMPTS {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(retry_backoff_ms(attempt)));
        }
        match ureq::get(&url)
            .set("User-Agent", &format!("Vortex-Launcher/{CURRENT_VERSION}"))
            .set("Accept", "application/vnd.github.v3+json")
            .timeout(std::time::Duration::from_secs(12))
            .call()
        {
            Ok(value) => {
                response = Some(value);
                break;
            }
            Err(ureq::Error::Status(code, value)) => {
                let retry_after = extract_retry_after_header(&value);
                last_err = classify_github_http_error(code, retry_after.as_deref());
                if !should_retry_http_status(code) {
                    return Err(last_err);
                }
            }
            Err(error) => last_err = format!("Could not reach GitHub Releases: {error}"),
        }
    }
    let response = response.ok_or(last_err)?;
    let value: Value = serde_json::from_reader(response.into_reader())
        .map_err(|error| format!("Invalid release JSON response: {error}"))?;
    let tag = value["tag_name"].as_str().unwrap_or("").trim().to_owned();
    let title = value["name"].as_str().unwrap_or(&tag).trim().to_owned();
    let changelog = value["body"]
        .as_str()
        .unwrap_or("New release with improvements and fixes.")
        .trim()
        .to_owned();
    let remote_version = tag.trim_start_matches(|ch| ch == 'v' || ch == 'V');
    if !is_newer_version(remote_version, CURRENT_VERSION) {
        return Ok(None);
    }

    let mut asset_name = String::new();
    let mut download_url = None;
    let mut size_bytes = 0;
    let mut asset_digest = None;
    if let Some(assets) = value["assets"].as_array() {
        for asset in assets {
            let name = asset["name"].as_str().unwrap_or("");
            if name.to_ascii_lowercase().ends_with(".apk") {
                asset_name = name.to_owned();
                download_url = asset["browser_download_url"].as_str().map(str::to_owned);
                size_bytes = asset["size"].as_u64().unwrap_or(0);
                asset_digest = asset["digest"].as_str().map(str::to_owned);
                break;
            }
        }
    }
    let expected_sha256 = extract_expected_sha256(asset_digest.as_deref(), &changelog, &asset_name);
    if download_url
        .as_deref()
        .is_none_or(|candidate| !is_trusted_release_asset(candidate))
    {
        return Err("Latest release does not provide a trusted GitHub APK asset.".into());
    }
    Ok(Some(ReleaseInfo {
        version: remote_version.to_owned(),
        tag_name: tag,
        title,
        changelog,
        download_url,
        asset_name,
        size_bytes,
        expected_sha256,
    }))
}

/// Initiates an update check on a background worker thread.
pub fn check_in_background() {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    set_status(UpdateStatus::Checking);
    if let Err(error) = std::thread::Builder::new()
        .name("UpdateChecker".into())
        .spawn(|| {
            match check_for_update() {
                Ok(Some(info)) => {
                    log::info!("New Vortex Launcher release available: {}", info.version);
                    set_status(UpdateStatus::Available(info));
                }
                Ok(None) => {
                    log::info!("Vortex Launcher is up to date (version {CURRENT_VERSION})");
                    set_status(UpdateStatus::Idle);
                }
                Err(error) => {
                    log::warn!("Update check failed: {error}");
                    set_status(UpdateStatus::Error(error));
                }
            }
            CHECKING.store(false, Ordering::SeqCst);
        })
    {
        CHECKING.store(false, Ordering::SeqCst);
        set_status(UpdateStatus::Error(format!("Failed to start update check: {error}")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parsing_and_comparison() {
        assert_eq!(parse_version("1.0.0"), (1, 0, 0, 0));
        assert_eq!(parse_version("v1.0.1"), (1, 0, 1, 0));
        assert_eq!(parse_version("1.2.3-dev.4"), (1, 2, 3, 4));
        assert_eq!(parse_version("V2.4.6.8"), (2, 4, 6, 8));
        assert!(is_newer_version("1.0.2", "1.0.1"));
        assert!(is_newer_version("1.1.0", "1.0.2"));
        assert!(!is_newer_version("1.0.0", "1.0.0"));
    }

    #[test]
    fn github_http_classification_and_retry_policy() {
        assert!(classify_github_http_error(429, Some("60")).contains("60s"));
        assert!(classify_github_http_error(403, None).contains("rate limit"));
        assert!(classify_github_http_error(404, None).contains("No published release"));
        assert!(classify_github_http_error(503, None).contains("503"));
        assert!(should_retry_http_status(408));
        assert!(should_retry_http_status(503));
        assert!(!should_retry_http_status(400));
        assert!(!should_retry_http_status(429));
        assert_eq!(retry_backoff_ms(1), 800);
        assert_eq!(retry_backoff_ms(10), 6400);
    }

    #[test]
    fn release_asset_links_are_https_github_apks_only() {
        assert!(is_trusted_release_asset("https://github.com/a/b/releases/download/v1.2.3/app.apk"));
        assert!(!is_trusted_release_asset("http://github.com/a/b/releases/download/v1.2.3/app.apk"));
        assert!(!is_trusted_release_asset("https://evil.example/a/b/releases/download/v1.2.3/app.apk"));
        assert!(!is_trusted_release_asset("https://github.com/a/b/releases/latest"));
    }
}
