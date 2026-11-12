# A-01 implement r1

## Deviation: Cargo.toml (outside the brief's rule)

Added `rustls = { version = "=0.23.46", default-features = false, features = ["std", "aws_lc_rs"] }`.
`Cargo.lock` only gains `"rustls"` in mssql-ui's dependency list: no new `[[package]]`, same version,
features already on through unification.

Why no fix within the rules exists:
- Only a `rustls` path can install a `CryptoProvider`. No direct dependency re-exports it
  (`tokio_rustls::rustls` exists, but tokio-rustls is only tiberius' dependency).
- A feature-flag-only fix does not hold: dropping ring (ureq `rustls` → `rustls-no-provider` +
  `rustls-webpki-roots`) makes ureq panic ("No CryptoProvider for Rustls") whenever ES connects before
  anything installed a default — ureq uses `get_default()`, which never auto-installs.
- aws-lc-rs cannot be dropped: tiberius pulls tokio-rustls with default features.
- redis 1.8.1 calls `rustls::ClientConfig::builder()`, which panics with two providers compiled in.

## Changes

| file | change |
|---|---|
| `Cargo.toml`, `Cargo.lock` | `rustls` direct dependency (above) |
| `src/main.rs` | `install_crypto_provider()` (private): aws-lc-rs as process default before `run_native`; `Err` → `eprintln`. Test: `rediss://` connect to a plain in-test TCP listener ends in `ConnectFailed` (no `CryptoProvider` in the message), thread survives |
| `src/ui/app.rs` | `drain_events` tells `TryRecvError::Disconnected` from `Empty`; a closed channel calls the existing `thread_stopped` after the events it still held |
| `src/ui/app/tests/tabs.rs` | test: dropped fake handle mid-query → tab `Failed("the connection thread stopped")`, rows kept, status line names it, second drain changes nothing |

Notes:
- Reused the existing `thread_stopped` (connection.rs): session and running tab fail with
  `the connection thread stopped`; the link stays (as on a failed send), so it shows the reason until the
  user disconnects. Repeated drains are idempotent.
- The fix sits on `link.events()`, so it covers SQL, Redis and ES links.
- Both new tests confirmed red without the fix (Redis thread: `Err(Disconnected)` after the rustls panic;
  tab test: still `Running`).
- No new public items; no `unwrap`/`expect` outside tests.

## Verification

`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green
(lib 1043 passed, bin 2 passed, rest green/ignored).

Live (env prefix from the brief, `--ignored --test-threads=1`):
- `live` 47 passed, `live_redis` 17 passed, `live_es` 7 passed.

One-off probe (not committed), with main's provider installed:
- SQL `encrypt: true, trust_cert: true` on 14330 → `Connected` (TLS works).
- ES `https://` on 19200 → `ConnectFailed { "received corrupt message of type InvalidContentType" }`:
  ureq reaches the rustls handshake on aws-lc-rs and fails cleanly (local ES is plain http).

## Open

- Live suites run with `encrypt` off (`ConnConfig::default()`) and without main's install, so they do not
  cover SQL TLS or ureq on aws-lc-rs; the probe above did. No local https ES to prove a full ES TLS handshake.
- `rediss://` against a real TLS Redis not tested (no TLS Redis locally); covered up to the handshake.
- `uat` suite not run (not named in the acceptance criteria).

KANBAN-DONE A-01
