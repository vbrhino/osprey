# Y-55 review: code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass.

Findings:
- src/store/views.rs:13 — `DAY_MS` repeats `ui::history::DAY_MS` (`pub(crate)`), and `ui/app/tests/recents.rs:9` has a third copy. Minor, taste only: importing it from `ui` into `store` would invert the layering, so the local const is defensible.

Checked, no finding:
- No `unwrap`/`expect` outside tests; `i64::try_from(..).unwrap_or(i64::MAX)` is fine.
- `unchecked_transaction` matches `ai.rs`, `tabs.rs`, `settings.rs`.
- `eprintln!` on prune failure matches `main.rs` and `store/db.rs`.
- No `#[allow]`, no dead code, no new dependency, public items have `///`.
- Tests name their bug in a comment; each catches a distinct bug.

VERDICT: accept

KANBAN-DONE Y-55
