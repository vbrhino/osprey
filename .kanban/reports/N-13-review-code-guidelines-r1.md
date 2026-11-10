# N-13 review — code-guidelines, round 1

Scope: `git diff build...HEAD` = `src/store/history.rs` (+415), commit d0cd106.
Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 174 passed / 0 failed.
No `#[allow(..)]`, no clones, no dead code; `contains` builds its one pattern `String` with exact capacity; borrows (`&DbKey`, `&str`) throughout.

## Findings (all non-blocking)

- `src/store/history.rs:50` — `history` uses `prepare` rather than `prepare_cached`. The panel runs this on every filter keystroke, so the same SQL gets re-parsed each time. `profiles.rs:72` uses `prepare` too, so this follows the house pattern. Fix only if the UI (N-18) ends up calling it per frame.
- `src/store/history.rs:306-313`, `343-350`, and the two `.map(|entry| entry.sql)` collects at `~265-283` — the same "history → Vec of SQL" closure appears four times in the tests. One `fn sqls(store, key, filter, limit) -> Vec<String>` helper next to `rows` would remove the duplication. Tests only.

VERDICT: accept
KANBAN-DONE N-13
