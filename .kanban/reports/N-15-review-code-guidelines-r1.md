# N-15 review — code-guidelines (r1)

Scope: `git diff build...HEAD` → `src/ui/session.rs` only.

Checks: `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` 180 passed, 0 failed.

## Findings

None actionable.

- `apply` moves `key` into `context`: no clone, no extra allocation.
- `ContextChanged` gets its own `match` arm; remaining no-op arms stay one `|` pattern. No `if let` chains.
- No `#[allow(..)]`, no dead code: `context` is `pub` state the app reads (routing is out of scope).
- Taste only, not blocking: `snapshot` (`src/ui/session.rs:580`) returns a 7-tuple; `Session` cannot derive `PartialEq` because of `ResultSet`, so the tuple is the cheapest way to compare. Clones there are test-only.

VERDICT: accept
KANBAN-DONE N-15
