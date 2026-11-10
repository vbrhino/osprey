# N-08 review — architecture, r1

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs`, as assigned in
`architecture.md`. No `Cargo.toml`, `lib.rs`, `mod.rs`, protocol or config changes. Public surface
unchanged (`spawn`, `WorkerHandle`, `Command`/`Event` as specified). `quote_ident` reused from
`db::catalog` per its listed signature. Gate (`check_read_only`) runs on the DB thread before any send;
backstop is separate `simple_query` calls on the same session, as the threading section prescribes. DB
thread owns the client; channels stay `std::sync::mpsc`; no shared state. Private `Connection` struct
is the minimum needed to keep `read_only` + last context with the client — not over-engineering.
`cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green.

Findings:

- `src/db/worker.rs:362` — when a batch fails *and* the rollback fails, `failed.get_or_insert(...)`
  keeps the batch error and drops the rollback error. The user is never told the backstop failed, so
  the session may still hold an open transaction with an undone-or-not write. Non-blocking: the next
  read-only `Execute` still ends with `IF @@TRANCOUNT > 0 ROLLBACK`, which clears every nesting level.
  Consider appending the rollback error to the message.
- Cross-facet (test-coverage, not this facet's verdict): `tests/live.rs`
  `a_read_only_connection_reads_its_rows_inside_a_transaction_it_undoes` — the third query is again a
  read-only `Execute`, so it also runs inside a fresh `BEGIN TRANSACTION` and `@@TRANCOUNT` is `1`,
  not `0`. The assertion `Some("0")` will fail on a live server. Expected value should be `1`
  (a missing rollback would show `2`).

VERDICT: accept
KANBAN-DONE N-08
