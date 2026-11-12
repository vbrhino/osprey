//! Counting the rows of a query on a connection of its own, so a paused run is left alone.

use std::sync::mpsc::{Receiver, channel};

use tokio::time::timeout;

use crate::conn::config::ConnConfig;
use crate::db::worker::{CONNECT_TIMEOUT, connect};
use crate::sql::readonly::check_read_only;

/// Counts with `query` (a `SELECT COUNT_BIG(*)`) on a short-lived connection opened from `cfg`;
/// the answer, or the reason there is none, arrives on the returned channel and `notify` is called
/// after it is sent. A read-only `cfg` refuses a query that does not only read.
pub fn spawn(
    cfg: ConnConfig,
    query: String,
    notify: impl Fn() + Send + 'static,
) -> Receiver<Result<u64, String>> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let answer = count(&cfg, &query);
        let _ = sender.send(answer);
        notify();
    });
    receiver
}

/// Runs `query` on a fresh connection and reads the one number it returns.
fn count(cfg: &ConnConfig, query: &str) -> Result<u64, String> {
    if cfg.read_only {
        check_read_only(query).map_err(|refused| refused.to_string())?;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let (mut client, _) = timeout(CONNECT_TIMEOUT, connect(cfg))
            .await
            .map_err(|_| "connecting timed out".to_owned())?
            .map_err(|error| error.to_string())?;
        let row = client
            .simple_query(query)
            .await
            .map_err(|error| error.to_string())?
            .into_row()
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "the count returned no row".to_owned())?;
        let rows = row
            .try_get::<i64, _>(0)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "the count was NULL".to_owned())?;
        u64::try_from(rows).map_err(|error| error.to_string())
    })
}
