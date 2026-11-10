# N-07 — implement r1

## Changed files

- `src/db/protocol.rs`
  - imports: `use crate::conn::config::{ConnConfig, DbKey}; use crate::db::catalog::{Item, Node};`
  - `Command`: added `Explore { request_id: u64, node: Node }` and `UseDatabase(String)`, between
    `Execute` and `Disconnect` as in `architecture.md`
  - `Event`: added `ContextChanged(DbKey)` (after `Disconnected`), and `Explored { request_id, node,
    items }`, `ExploreFailed { request_id, node, message }`, `UseFailed { database, message }`
    (after `QueryFailed`)
  - variant order, names, field names and types are exactly the ones in `architecture.md`; no derive
    changed (`Command` stays without `Debug`, `Event` keeps `#[derive(Debug)]`)
- `src/db/worker.rs` (`handle` only): placeholder arms — `Explore` answers `ExploreFailed`,
  `UseDatabase` answers `UseFailed`, both with message `"not implemented"`
- `src/ui/session.rs` (`apply` only): one arm grouping `ContextChanged`/`Explored`/`ExploreFailed`/
  `UseFailed` as no-ops (the app routes them)

No tests added (brief: this card adds data shapes only). No `Cargo.toml` change, no new dependency,
no `#[allow(..)]`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green:

- `cargo fmt` — no changes left (working tree clean afterwards)
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings
- `cargo test -q` — unit: `119 passed; 0 failed; 2 ignored`; doc-tests `2 passed`; `tests/live.rs`
  `6 ignored` (live tests need `MSSQL_TEST_HOST/PORT/PASSWORD`; no server was contacted)

## Commit

`337f60d N-07: Protocol: explore, use database, context events` (branch-local, not pushed)

## Left open

- Worker arms are placeholders by design: real `Explore` behaviour is N-09, read-only gate +
  context query + real `USE` is N-08.
- `Session` still has no `context: Option<DbKey>` field; `architecture.md` lists it under
  `ui/session.rs M-12, N-15 (context)`, and this card's scope is "new events change nothing", so the
  field and its `ContextChanged` handling land with N-15.
- `ui/app.rs` needs no change: its event match already has a `_ => {}` arm, so the new events compile
  through it untouched.

KANBAN-DONE N-07
