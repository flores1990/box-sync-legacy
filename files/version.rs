//! Static build info for Box Sync Legacy.

pub const BUILD_VERSION: &str  = "v1.8.27";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "08d0b1abbfe2";
pub const BUILD_TIMESTAMP: u64 = 1721979126;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Box Sync Legacy", BUILD_VERSION, BUILD_CHANNEL)
}
