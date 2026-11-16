//! Static build info for Video Copilot Twitch 3.

pub const BUILD_VERSION: &str  = "v3.2.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "52b6bc1565c7";
pub const BUILD_TIMESTAMP: u64 = 1783375633;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Video Copilot Twitch 3", BUILD_VERSION, BUILD_CHANNEL)
}
