# N-08 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`).
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: clean, all pass (live tests ignored).
No `unwrap`/`expect` outside tests, no `#[allow]`, no `Cargo.toml` change, private items documented, tests at bottom / in `tests/live.rs`, each with a bug comment.

## Findings

- `src/db/worker.rs:239,250-275` — `context()` and `text_of()` build error `String`s (`to_string()`, `format!("... column {at}")`) that `report_context` drops via `let Ok(key) = ... else { return true }`. Error payload nobody reads = dead code with allocations. Return `Option<DbKey>` (`.ok()?` / `try_get(..).ok().flatten()`), or surface the message somewhere; as written the `Result<_, String>` signature promises a diagnostic that never exists.
- `src/db/worker.rs:363` — `failed.get_or_insert(error.to_string())` allocates the rollback message even when `failed` already holds the batch error and the new string is discarded. `get_or_insert_with(|| error.to_string())` is the idiom. Minor (only on a failed rollback), but it is the clippy `or_fun_call` pattern.
- `src/db/worker.rs:129` — `let read_only = cfg.read_only;` copies a field of a value still borrowed in scope (`&cfg` used in the same arm); use `cfg.read_only` at the `Connection { .. }` literal. Trivial.

Out of facet, for the functional/architecture reviewer: at `:363` a failing rollback after a failed batch is swallowed (only the batch error is reported), and a failed context query right after connect leaves `context: None` with no `ContextChanged` ever sent for that connection.

VERDICT: accept
KANBAN-DONE N-08
