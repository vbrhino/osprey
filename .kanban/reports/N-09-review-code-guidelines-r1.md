# N-09 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (src/db/worker.rs, tests/live.rs). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean.

## Findings

- tests/live.rs:115 (`children_of`) — returns `Vec<Item>` via `items.clone()`; it could return `&[Item]` borrowed from the event, and `names_of` could collect `Vec<&str>`. Why: avoids a clone per call. Test-only, not a hot path, so non-blocking.

No other findings: the `Explore` arm is a single `match` on `connection.as_mut()`, borrows `&node` into `catalog::children` and moves it into the event, no dead code, no `#[allow(..)]`.

VERDICT: accept

KANBAN-DONE N-09
