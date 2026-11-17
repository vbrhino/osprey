//! Counting the rows of a query on a connection of its own, so a paused run is left alone.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use tokio::time::timeout;

use crate::conn::config::ConnConfig;
use crate::db::worker::{CONNECT_TIMEOUT, connect};
use crate::sql::readonly::check_read_only;

/// How long a count waits before it looks at the cancel flag again.
const CANCEL_POLL: Duration = Duration::from_millis(50);

/// What a count answers when the link it was asked on cancelled it.
const CANCELLED: &str = "the count was cancelled";

/// Counts with `query` (a `SELECT COUNT_BIG(*)`) on a short-lived connection opened from `cfg`;
/// the answer, or the reason there is none, arrives on the returned channel and `notify` is called
/// after it is sent. A read-only `cfg` refuses a query that does not only read. The count ends as
/// cancelled as soon as `cancel` is set, and its connection goes with it: the link that raised the
/// flag takes its running count down with it.
pub fn spawn(
    cfg: ConnConfig,
    query: String,
    cancel: Arc<AtomicBool>,
    notify: impl Fn() + Send + 'static,
) -> Receiver<Result<u64, String>> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let answer = count(&cfg, &query, &cancel);
        let _ = sender.send(answer);
        notify();
    });
    receiver
}

/// Runs `query` on a fresh connection and reads the one number it returns; a `cancel` flag set
/// while it waits ends it, with the connection it was reading from.
fn count(cfg: &ConnConfig, query: &str, cancel: &AtomicBool) -> Result<u64, String> {
    if cfg.read_only {
        check_read_only(query).map_err(|refused| refused.to_string())?;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let opened = cancellable(timeout(CONNECT_TIMEOUT, connect(cfg)), cancel).await;
        let (mut client, _) = match opened {
            Some(Err(_)) => return Err("connecting timed out".to_owned()),
            Some(Ok(Err(error))) => return Err(error.to_string()),
            Some(Ok(Ok(connection))) => connection,
            None => return Err(CANCELLED.to_owned()),
        };
        let read = async {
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
        };
        match cancellable(read, cancel).await {
            Some(answer) => answer,
            None => Err(CANCELLED.to_owned()),
        }
    })
}

/// Waits for `work`, looking at `cancel` every [`CANCEL_POLL`] that it takes; `None` means the flag
/// was set first and `work` — with the connection it holds — is dropped. The future is re-polled,
/// never restarted, so a server that stays silent is never asked the same thing twice.
async fn cancellable<T>(work: impl Future<Output = T>, cancel: &AtomicBool) -> Option<T> {
    tokio::pin!(work);
    loop {
        match timeout(CANCEL_POLL, &mut work).await {
            Ok(value) => return Some(value),
            Err(_) if cancel.load(Ordering::Relaxed) => return None,
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A wait that only watches for its work to finish hangs on a server that never answers: a set
    // flag has to end a wait on work that is never ready.
    #[test]
    fn a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let cancel = AtomicBool::new(true);
        assert!(
            runtime
                .block_on(cancellable(std::future::pending::<()>(), &cancel))
                .is_none()
        );
    }

    // A wait that reads its flag the wrong way round stops a count on a server that answers: work
    // that takes longer than one look comes back while the flag is down.
    #[test]
    fn an_unset_cancel_flag_lets_work_that_takes_a_while_through() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let idle = AtomicBool::new(false);
        assert_eq!(
            runtime.block_on(cancellable(
                async {
                    tokio::time::sleep(CANCEL_POLL * 2).await;
                    5_u64
                },
                &idle
            )),
            Some(5)
        );
    }
}
