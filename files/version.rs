//! Static build info for Hex Rays Ida Pro.

pub const BUILD_VERSION: &str  = "v1.2.16";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "04de6a79555d";
pub const BUILD_TIMESTAMP: u64 = 1735599000;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Hex Rays Ida Pro", BUILD_VERSION, BUILD_CHANNEL)
}
