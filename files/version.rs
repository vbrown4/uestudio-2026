//! Static build info for Uestudio 2026.

pub const BUILD_VERSION: &str  = "v2.6.4";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "192440527a38";
pub const BUILD_TIMESTAMP: u64 = 1766745242;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Uestudio 2026", BUILD_VERSION, BUILD_CHANNEL)
}
