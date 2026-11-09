# M-15 review — code-guidelines (r1)

Scope: `git diff build...HEAD` = `tests/live.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: green.

## Findings

- `tests/live.rs:24-27` (minor, non-blocking) — `MSSQL_TEST_PORT` that is set but not a `u16` (`14330x`, `70000`) is folded into `None` by `.ok()` and hits the same "together name the server" panic as an unset variable. The message still names all three variables, so the card's criterion holds, but it sends the developer looking for a missing variable instead of a bad value. Option: a separate arm or `unwrap_or_else(|e| panic!("MSSQL_TEST_PORT is not a port: {e}"))` on the parse.

No other findings: no clones that could be borrows (`config` is moved into `Command::Connect` after `display_name()` borrows it), no `if let` chains (one `match` on the triple), no dead code, no `#[allow]`, no literal host or port left in the file.

VERDICT: accept

KANBAN-DONE M-15
