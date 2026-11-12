# A-13 implement r1 — blocked

## Changed
Nothing. No tracked file touched, no commit.

## Why blocked
tiberius 0.13.0 (`=0.13.0`, pinned) exposes no public route to PRINT/info messages, per-statement row counts, or more than one server error from a `simple_query` batch.

| Criterion | Lost at |
|---|---|
| `PRINT 'hello'` in Messages | `src/tds/stream/query.rs` `QueryStream::poll_next`: only `NewResultset` and `Row` are yielded; `_ => continue` drops `ReceivedToken::Info`. `QueryItem` has only `Row` and `Metadata`. |
| `n rows affected` | Same `_ => continue` drops `Done`/`DoneInProc`/`DoneProc` (the counts). `ExecuteResult::rows_affected()` (`src/result.rs:74,166`) exists only for `Client::execute` (RPC, rows drained), unusable for a mixed script. |
| Two errors both show | `src/tds/stream/token.rs` `get_error`: `last_error` keeps only the first `TokenError`; later ones are discarded (`if self.last_error.is_none()`). The stream then fails once with that first error. |

Also: `ReceivedToken`, `TokenInfo`, `TokenDone` are not re-exported (`src/lib.rs:244-255`); `Config` has no message handler.

Interface gap: `.kanban/architecture.md` defines no Messages event, no `Tab` messages field, no rows-affected type. `Event`/`Tab` signatures there are "binding" and the brief forbids public items beyond them, so a new `Event` variant and `Tab` field also need the overseer's sign-off.

## Workarounds rejected (each breaks a stated constraint)
- `[patch.crates-io]` / vendored tiberius: dependency change by another door, outside Boundaries.
- Capturing tiberius `tracing` events: needs `tracing` as a direct dependency.
- Tap on the TCP stream: ciphertext once TLS is on.
- T-SQL rewrite (`SELECT @@ROWCOUNT` etc.): wrong per statement, no help for PRINT or errors.

## Decisions for the overseer
- (a) Fork/patch tiberius so `QueryItem` carries `Info`, `Done{rows}` and all `Error` tokens (touches Cargo.toml or `.cargo/config.toml`, vendors the crate).
- (b) Move to a tiberius version or fork that exposes them, if one exists.
- (c) Re-scope the card.
- Whichever: add the Messages event/field signatures to `architecture.md`.

## Verification (untouched tree)
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1077 passed, 0 failed, ignored live tests not run).

KANBAN-BLOCKED A-13
