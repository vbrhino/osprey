# Y-55 review — architecture

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings`, `cargo test -q` all green (2025 passed).

Scope: only `store/recents.rs`, `store/views.rs`, `ui/app.rs`, a new test module. No Cargo/lib/mod changes beyond the test `mod housekeeping;`. Threading untouched: pruning runs synchronously in `App::new` before the UI exists, as `prune_history` did. No new traits or generics.

Findings:

- src/ui/app.rs:829 — `prune_store` loops over a `[(&str, Result)]` array and returns `Vec<String>` just so a test can assert it. Slightly more machinery than two calls, but it is what makes the "one failure does not stop the other" criterion testable. Taste, not a defect.
- src/ui/app.rs:504 — failures go to `eprintln!`, the same sink the store uses (`store/db.rs:208`, `secrets.rs:107`), so it fits the codebase. Acceptable.
- `.kanban/architecture.md` (not in the diff) — `touch_object` signature unchanged. `RECENT_ROWS_PER_SERVER`, `INDEX_VIEW_RETENTION_DAYS` and `prune_index_views` are new public items and not listed there. The doc has no `prune_history` entry either, so the omission is consistent. Not blocking.

No actionable defects. The acceptance criteria are covered:
- 600 touches leave 500 rows, the newest kept, another server untouched.
- A view past 180 days is pruned and a fresh one stays.
- A pruning failure is logged and startup continues (trigger-based test).

VERDICT: accept

KANBAN-DONE Y-55
