//! Construction of the conda package cache, including shared read-only layers.

use std::{ffi::OsStr, path::PathBuf};

use rattler::package_cache::PackageCache;

/// Colon-separated (`;` on Windows) list of additional package cache
/// directories that are queried before the writable cache.
pub const CACHE_LAYERS_ENV_VAR: &str = "RATTLER_CACHE_LAYERS";

/// Constructs a [`PackageCache`] honoring `RATTLER_CACHE_LAYERS`.
///
/// The extra layers are typically shared read-only caches, e.g. on CVMFS;
/// `writable_path` stays the write target. Without the variable this is
/// identical to [`PackageCache::new`].
pub fn layered_package_cache(writable_path: impl Into<PathBuf>) -> PackageCache {
    let paths = layer_paths(
        std::env::var_os(CACHE_LAYERS_ENV_VAR).as_deref(),
        writable_path.into(),
    );
    if paths.len() > 1 {
        tracing::debug!("using layered package cache: {paths:?}");
    }
    PackageCache::new_layered(paths, false, Default::default())
}

fn layer_paths(layers: Option<&OsStr>, writable_path: PathBuf) -> Vec<PathBuf> {
    layers
        .map(|layers| std::env::split_paths(layers).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|path| !path.as_os_str().is_empty())
        .chain(std::iter::once(writable_path))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_precede_the_writable_cache() {
        let joined = std::env::join_paths(["/a", "", "/b"]).unwrap();
        assert_eq!(
            layer_paths(Some(&joined), "/w".into()),
            ["/a", "/b", "/w"].map(PathBuf::from)
        );
        assert_eq!(layer_paths(None, "/w".into()), [PathBuf::from("/w")]);
    }
}
