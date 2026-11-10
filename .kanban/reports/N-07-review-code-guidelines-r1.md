# N-07 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (src/db/protocol.rs, src/db/worker.rs, src/ui/session.rs).

Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` green (119 + 2 passed, 0 failed).

Findings: none.

- protocol.rs: variants match `.kanban/architecture.md` field for field; every variant and field has a doc comment; `Command` stays non-`Debug` (password), `Event` keeps `#[derive(Debug)]` (Node/Item/DbKey all derive Debug).
- worker.rs:132-148: owned `node`/`database` moved from the command into the event, no clone; `.to_owned()` matches the existing literal-message style; placeholders sit in the existing `match`.
- session.rs:101-106: one or-pattern arm with a comment, no wildcard `_` that would hide later variants; no `#[allow]`, no dead code.

VERDICT: accept
KANBAN-DONE N-07
