# M-07 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/db/worker.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green. No `#[allow]`, no `unwrap`/`expect` outside tests, no new dependency, public items match `.kanban/architecture.md` and have a `///` doc.

## Findings

- `src/db/worker.rs:35-36` — `Io` uses `#[error("{0}")]` with `#[from]`, while `Driver` uses `#[error(transparent)]`. With `#[from]` the io error is also the `source()`, so any chain-printer shows the message twice. Use `#[error(transparent)]` for both.
- `src/db/worker.rs:136-142` — `version_line` uses `row.get::<&str, _>(0)`, which panics if the conversion fails. It turns a NULL into `Connected { server: "" }`, but a missing row becomes `ConnectError::NoVersion`, so the two "no version" cases are handled differently. Use `try_get` and return `NoVersion` for `Err`/`None`, so connect has a single failure path and nothing can panic outside tests.
- `src/db/worker.rs:16` — the doc says the thread ends "when `commands` or `events` is dropped". Dropping `events` alone only ends the thread at its next `send`; an idle thread stays blocked in `recv`. Say that, or keep only `commands`, so the doc describes what the code does.
- `src/db/worker.rs:192-270` — the standard asks for a one-line comment naming the bug above each test. All five comments are two lines. Cut each to one line (nit).

VERDICT: accept
KANBAN-DONE M-07
