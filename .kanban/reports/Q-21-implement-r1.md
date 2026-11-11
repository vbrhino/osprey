# Q-21 — implement report (r1)

Branch `kanban/Q-21`, commit `9980a69 Q-21: Redis worker thread`.

## Files

| File | Change |
| --- | --- |
| `src/kv/protocol.rs` | new: `KvConfig` (hand-written `Debug`, password `***`), `from_conn`, `url()`, `KvCommand`; private `percent_encode` |
| `src/kv/worker.rs` | new: `KvHandle`, `spawn`, sync thread loop mirroring `db/worker.rs` (`Uplink` sends then `notify`), connect + `INFO server`, per-line Execute, pipelined Scan, context reporting |
| `src/db/protocol.rs` | `Event::KeysScanned { request_id, prefix, keys, complete }`, `Event::ScanFailed { request_id, prefix, message }` |
| `src/kv/mod.rs` | `pub mod protocol; pub mod worker;` |
| `src/ui/session.rs` | compile fix only: the two new variants added to the ignore arm of `Session::apply` |
| `tests/live_redis.rs` | new: 7 `#[ignore]` live tests, env-named server, own key prefix per test, keys deleted at the end |

## Behaviour as specified

- `from_conn`: database empty/blank → 0, `0..=15` → that db, anything else `Err`. `url()`:
  `redis://`/`rediss://`, user and password percent-encoded (everything outside RFC 3986 unreserved),
  no `@` when both are empty, IPv6 host bracketed, `/db` path, `#insecure` fragment when insecure.
- Connect: `Client::open(url)` → `get_connection_with_timeout(10 s)` → `set_read_timeout(30 s)` →
  `INFO server` → `Connected { server: "Redis <redis_version>" }` + `ContextChanged(DbKey {
  server_name: "redis://host:port", database: "<db>" })`; any failure → `ConnectFailed` with the
  message. A server that will not answer `INFO` still connects, as `Redis`.
- Execute: one command per non-empty line; parse error, gate refusal or a server error reply →
  `QueryFailed` (server errors as `<CODE> <server text>`) and the rest of the script is skipped;
  otherwise `ResultStarted`/`Rows` per line through `kv::reply::shape` and one `QueryDone` with the
  total rows. `allow_write: true` skips `check_read_only` for that Execute only. `SELECT n` moves the
  session and the context event follows the end event.
- Scan: `SCAN <cursor> MATCH <escaped prefix>* COUNT 1000` until cursor 0 or 10 000 keys, keys sorted
  and deduplicated (`SCAN` can repeat a key across a rehash), `TYPE` per key in one pipeline →
  `KeysScanned { keys sorted, complete: cursor reached 0 }`; failure → `ScanFailed`.
- Glob escape: `*`, `?`, `[`, `]`, `\` each get a backslash.
- Cancel flag cleared at the start of Execute and Scan, checked between lines and between scan rounds
  (a cancelled scan answers `ScanFailed "cancelled"`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy exit 0 with no warnings (also after `cargo clean -p mssql-ui`), `cargo test -q` →
`797 passed; 0 failed; 5 ignored` (lib) + `2 passed` (example) + 43/7 ignored live tests.

Live Redis run:

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
  cargo test --test live_redis -- --ignored
```

→ `7 passed; 0 failed`: connect (version + `redis://host:port` / db), GET and HGETALL as their own
tables, read-only refuses SET and the key keeps its old value, the override lets one SET through and
the next run of the same line is refused again, scan of a prefix with 3 keys returns them sorted with
their types, `SELECT 3` moves the session and the context, a bad command reaches the UI in the
server's own words.

## Left open

- No live test for the cancel flag between lines or for the 30 s read timeout: both need a command
  that stalls, which the card's live list does not ask for. The flag handling is unit-tested (cleared
  before a query starts).
- Two live tests beyond the five the card names (server-error wording, `SELECT` context) — they cover
  two acceptance criteria that the named five do not.
- UI wiring is out of scope: `Backend::Kv(KvHandle)` in `ui/link.rs` and the key tree (Q-22, Q-24)
  are not touched; the new events are ignored by the app for now.

KANBAN-DONE Q-21
