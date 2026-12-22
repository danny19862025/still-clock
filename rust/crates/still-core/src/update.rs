//! Reading GitHub's latest-release answer.
use crate::links;
use serde_json::Value;

pub const LATEST_API: &str = "https://api.github.com/repos/danny19862025/still-clock/releases/latest";
pub const LINUX_ARCHIVE: &str = "Still-linux-x64.tar.gz";

pub type Version = (u32, u32, u32);

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseInfo {
    pub version: Version,
    pub page_url: String,
}

pub fn text(v: Version) -> String {
    format!("{}.{}.{}", v.0, v.1, v.2)
}

pub fn current() -> Version {
    parse_version(crate::VERSION).unwrap_or((0, 0, 0))
}

/// Parses "v2.4.0" or "2.4"; `None` if it is not a plain release number.
pub fn parse_version(tag: &str) -> Option<Version> {
    let parts: Vec<&str> = tag.trim().trim_start_matches(['v', 'V']).split('.').collect();
    if !(2..=3).contains(&parts.len()) || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let number = |i: usize| parts.get(i).map_or(Some(0), |p| p.parse().ok());
    Some((number(0)?, number(1)?, number(2)?))
}

/// Drafts, pre-releases and odd tags are rejected, and only this repository's pages are trusted.
pub fn parse_latest(json: &str) -> Result<ReleaseInfo, String> {
    let root: Value = serde_json::from_str(json).map_err(|_| "GitHub returned an unexpected response.")?;
    if !root.is_object() {
        return Err("GitHub returned an unexpected response.".into());
    }
    if root["draft"] == true || root["prerelease"] == true {
        return Err("No stable release is available.".into());
    }
    let version = root["tag_name"].as_str().and_then(parse_version).ok_or("The latest release has no version number.")?;
    let page = root["html_url"].as_str().filter(|u| u.starts_with(&format!("{}/", links::REPOSITORY)));
    Ok(ReleaseInfo { version, page_url: page.unwrap_or(links::RELEASES).to_string() })
}

pub fn summary(latest: &ReleaseInfo, current: Version) -> String {
    if latest.version > current {
        format!("Still {} is available. You have {}.", text(latest.version), text(current))
    } else {
        format!("You're up to date. Installed: {}; latest: {}.", text(current), text(latest.version))
    }
}
