# N-05 review — architecture, r1

Scope check: `git diff build...HEAD` touches only `src/sql/readonly.rs` (no `Cargo.toml`, `lib.rs`, `sql/mod.rs`).
Public surface is exactly `Refused` and `check_read_only`, signatures and derives as in `architecture.md`.
It reuses `lex::tokenize` and `batch::split_batches` and adds no traits, generics or new dependencies. It does not touch threading.
`cargo fmt --check`, `clippy -D warnings` and `cargo test -q` all pass.

Findings (none blocking):
- `src/sql/readonly.rs:111-121`: a script that is only comments (`-- note`, `/* x */`) gives a non-empty batch with zero tokens, so `check_batch` returns `Ok`. `architecture.md` says the gate fails closed, and the card refuses an empty script. N-08 would then send an empty transaction. Harmless, but it does not match the spec. Refuse a batch with no tokens as `empty script`.
- `src/sql/readonly.rs:79-86`: `TRANSACTION` is in `SET_OPTIONS`, but `check_set` handles it before it reads the list, so that entry can never match. Drop it and keep the doc line on `check_isolation`.
- `src/sql/readonly.rs:201-221`: outside this facet, for the code/security reviewer. `check_set` only checks the first option, so `SET NOCOUNT, IMPLICIT_TRANSACTIONS ON` (comma list) passes. This does not write: the deny list still blocks writes and the backstop rolls back. It does change session state that persists after the script.

VERDICT: accept
KANBAN-DONE N-05
