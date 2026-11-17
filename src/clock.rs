//! The one clock the app timestamps with.

use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the unix epoch: the clock history, recents, index views and Pulsar pages run on.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches: the clock counting seconds, or a failed read falling back to 0 — either dates every
    /// recent object to 1970 and shows every history row as "N d ago".
    #[test]
    fn clock_reads_milliseconds() {
        let now = now_ms();
        assert!(now > 1_000_000_000_000, "{now} is not milliseconds");
        assert!(now < 100_000_000_000_000, "{now} is past milliseconds");
    }
}
