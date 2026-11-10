# P-28 review — code-guidelines (r1)

Checked: `git diff build...HEAD` (only `src/store/ai.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code, no `unwrap` outside tests. Transaction pattern matches `tabs.rs`. Brief had no `## Standards` section; judged on idiomatic Rust.

Findings:
- src/store/ai.rs:112 — `StoredProvider::provider(&self)` clones `name` and `program`, then the caller discards the row — consuming `self` would move them. Cold path (settings load), taste only; no action required.
- src/store/ai.rs:50-67 — `match provider.id` with an inner `if updated > 0` is fine; no change needed.

No actionable defects.

VERDICT: accept

KANBAN-DONE P-28
