# P-24 review — code-guidelines (r4)

fmt, clippy (-D warnings) and tests (592 passed) clean; no `#[allow]`.

## r3 findings

1. Tab identity — fixed. `Tab.id: u64` issued by `Tabs::fresh_tab` (src/ui/tabs.rs:135); `show_tab_results` (src/ui/app/view.rs:54) and `show_plans` (src/ui/app.rs:442) compare ids. Address heuristic is gone; a rename keeps the id, a close/add gets a new one. Tests cover distinct ids on restore and after close.
2. Per-frame `saved()` — fixed. No `saved()` call in the frame path; it runs only in `save_tabs`, gated by `save_tabs_when_due` (30 s) and on exit.
3. `&mut Tab` helpers, 6. `result_slots` allocation — unchanged, not blocking.

No new defects from the fix.

VERDICT: accept

KANBAN-DONE P-24
