//! Static build info for Avid Pro Tools Artist.

pub const BUILD_VERSION: &str  = "v3.7.23";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "faa735599efe";
pub const BUILD_TIMESTAMP: u64 = 1788202565;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Avid Pro Tools Artist", BUILD_VERSION, BUILD_CHANNEL)
}
