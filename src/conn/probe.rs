//! The check a profile form runs before the profile is saved: one short-lived connection.

use std::time::Instant;

use crate::conn::config::ConnConfig;
use crate::store::profiles::Kind;
use crate::{db, es, kv, pulsar};

/// Connects to the server `cfg` describes on `kind`'s engine, once, and closes the connection again:
/// `Connected: <server version>, <ms> ms`, or the text a failed connect shows. Nothing is written
/// and no user script runs.
pub fn test_connection(kind: Kind, cfg: &ConnConfig) -> Result<String, String> {
    let started = Instant::now();
    let server = match kind {
        Kind::Mssql => db::worker::test_connect(cfg)?,
        Kind::Redis => kv::worker::test_connect(cfg)?,
        Kind::Elastic => es::worker::test_connect(cfg)?,
        Kind::Pulsar => pulsar::worker::test_connect(cfg)?,
    };
    Ok(format!(
        "Connected: {server}, {} ms",
        started.elapsed().as_millis()
    ))
}
