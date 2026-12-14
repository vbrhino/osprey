//! What this build is: the crate version, the commit it came from, and when that commit was made.
//! The window title, Settings and `--version` all carry it, so a running Osprey can be named
//! without a release page to look it up in.

/// The crate version; the same for every build until a release says otherwise.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The commit this build was made from: nearest tag plus distance, or the short hash; `-dirty`
/// when the tree was not clean; `unknown` when git could not be asked.
pub const BUILD_ID: &str = env!("OSPREY_BUILD_ID");

/// When that commit was made, as the commit records it, offset included; `unknown` when git could
/// not be asked.
pub const COMMIT_TIME: &str = env!("OSPREY_COMMIT_TIME");

/// The build short enough for a window title: `0.1.0 · 8b6c20e`.
pub fn short() -> String {
    format!("{VERSION} · {BUILD_ID}")
}

/// The build and when its commit was made: `0.1.0 · 8b6c20e · 2026-11-20 13:43 +0100`.
pub fn summary() -> String {
    format!("{} · {COMMIT_TIME}", short())
}

#[cfg(test)]
mod tests {
    use super::{BUILD_ID, COMMIT_TIME, VERSION, short, summary};

    // Every field has to carry something: an empty one would read as a version rather than as a
    // build that could not be named.
    #[test]
    fn the_build_names_itself_in_full() {
        for field in [VERSION, BUILD_ID, COMMIT_TIME] {
            assert!(!field.is_empty(), "{field:?}");
        }
        let line = summary();
        assert!(line.starts_with(VERSION), "{line}");
        assert!(line.contains(BUILD_ID), "{line}");
        assert!(line.contains(COMMIT_TIME), "{line}");
        assert_eq!(short(), format!("{VERSION} · {BUILD_ID}"));
    }
}
