//! Static build info for Movavi Slideshow Maker 2025.

pub const BUILD_VERSION: &str  = "v2.5.28";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "a99b3a2767a4";
pub const BUILD_TIMESTAMP: u64 = 1787287230;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Movavi Slideshow Maker 2025", BUILD_VERSION, BUILD_CHANNEL)
}
