//! Static build info for Eastwest Hollywood Solo Violin.

pub const BUILD_VERSION: &str  = "v1.0.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "a8b496ebd72f";
pub const BUILD_TIMESTAMP: u64 = 1773388893;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Eastwest Hollywood Solo Violin", BUILD_VERSION, BUILD_CHANNEL)
}
