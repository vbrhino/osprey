# M-15 review — architecture (r1)

Scope checked: `git diff build...HEAD` = one commit (93b6aa9), one file, `tests/live.rs`.

- No change under `src/`, `Cargo.toml`, `lib.rs`/`mod.rs`: card stays in its file.
- `tests/live.rs` holds no literal host or port (`grep 1433|localhost|127.0` empty); host, port, password all from env, no fallback.
- Failure message names the three variables; `//!` doc names them; `#[ignore]` reasons updated.
- No new abstraction: one `match` over three `Option`s in `live_server()`; reuses existing `ConnConfig::display_name()` (no password in it) for the connect assertion.
- Threading untouched: still `std::sync::mpsc` via `spawn`/`WorkerHandle`, client owned by the DB thread.
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: green.

Findings: none.

VERDICT: accept
KANBAN-DONE M-15
