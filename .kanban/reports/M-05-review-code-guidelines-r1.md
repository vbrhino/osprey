# M-05 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (1ad7c06, `src/conn/config.rs` +93).
Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 18 passed / 1 ignored.

## Findings

- `src/conn/config.rs:10` — field doc "1433 is the default" is untrue in this code: the mandated `#[derive(Default)]` gives `port: 0`, and nothing here sets 1433. — A `///` doc that contradicts `ConnConfig::default()` misleads the form (M-11) into trusting the default. Reword to what holds, e.g. "TCP port the server listens on (SQL Server's usual port is 1433)." Non-blocking.

No other findings: borrows throughout (`&self.host`, `&self.database`, `AuthMethod::sql_server(&str, &str)`), no clones, `display_name` uses `match` not `if let` chains, `String` allocation only in `display_name` (not a hot path), no dead code, no `#[allow]`, no `unwrap`/`expect` outside tests, every public item has a one-line `///`, tests at file bottom each with a bug-naming comment.

VERDICT: accept
KANBAN-DONE M-05
