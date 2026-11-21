//! Static build info for Substance Modeler.

pub const BUILD_VERSION: &str  = "v2.7.19";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "41e313bb2121";
pub const BUILD_TIMESTAMP: u64 = 1762413313;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Substance Modeler", BUILD_VERSION, BUILD_CHANNEL)
}
