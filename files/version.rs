//! Static build info for Veeam Backup Professional 2026.

pub const BUILD_VERSION: &str  = "v1.7.18";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "9ce3c6911adf";
pub const BUILD_TIMESTAMP: u64 = 1713258637;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Veeam Backup Professional 2026", BUILD_VERSION, BUILD_CHANNEL)
}
