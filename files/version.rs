//! Static build info for Yumi Multiboot Portable.

pub const BUILD_VERSION: &str  = "v4.0.21";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c70a8d81e668";
pub const BUILD_TIMESTAMP: u64 = 1733266809;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Yumi Multiboot Portable", BUILD_VERSION, BUILD_CHANNEL)
}
