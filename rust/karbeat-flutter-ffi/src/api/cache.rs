//! Measuring and clearing the app cache.

use flutter_rust_bridge::frb;
use karbeat_core::core::file_manager::cache::{self, CacheUsage};

/// Disk space the app cache takes.
#[derive(Clone, Copy, Debug)]
#[frb(dart_metadata=("freezed"))]
pub struct UiCacheUsage {
    pub total_bytes: u64,
    /// The part [`clear_app_cache`] would free.
    pub clearable_bytes: u64,
}

impl From<CacheUsage> for UiCacheUsage {
    fn from(usage: CacheUsage) -> Self {
        Self {
            total_bytes: usage.total_bytes,
            clearable_bytes: usage.clearable_bytes,
        }
    }
}

/// Measures the app cache.
pub fn app_cache_usage() -> anyhow::Result<UiCacheUsage> {
    Ok(cache::cache_usage()?.into())
}

/// Deletes cached files that no running app uses and returns what is left.
pub fn clear_app_cache() -> anyhow::Result<UiCacheUsage> {
    Ok(cache::clear_cache()?.into())
}
