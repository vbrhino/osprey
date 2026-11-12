# F-06 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]` in the change.

Findings (all minor, none a defect):

- src/ui/app/refresh.rs:~140 (`refresh_step`) — `Vec<u64>` collected and `status.clone()` taken on every frame, even when no tab refreshes — hot path allocation; use `self.refreshes.retain(|id, _| self.tabs.ids().any(..))` (or return early when `refreshes` is empty) and `match &self.tabs.active().status` / `matches!` instead of cloning `Status`.
- src/ui/app/refresh.rs:~245 (`show_refresh_menu`) — `diag::parse(&state.sql, ..)` and `sync_active_tab()` run every frame to learn `delta_key` — repeated parse on the paint path; store the key in `Refresh` when it begins.
- src/ui/app/refresh.rs:~236 — `a || b && c` mixes precedence without parentheses — readability; parenthesise `(tab.sets.is_empty() && !contains)`.
- src/model/delta.rs `is_numeric` — final `seen && (...)`: `seen` is implied by the second operand and the `seen` bookkeeping is dead; drop it.
- src/ui/app/run.rs `start_run` — two adjacent `bool` params (`allow_write`, `refresh`) — easy to transpose at call sites; taste, not blocking.

VERDICT: accept

KANBAN-DONE F-06
