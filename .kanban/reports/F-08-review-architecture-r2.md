# F-08 review — architecture (r2)

- r1 defect (scroll_to_me every frame): fixed. `scroll_to` is `clicked`, set only on the frame the list entry is clicked; nodes scroll only when `view.scroll_to == Some(index)`. No new defect: the list is drawn before the tree, so the scroll fires on the click frame.
- r1 minor (selection key = statement text): unchanged, was non-blocking.
- Scope still held (plan.rs, plan_view.rs, tests/live.rs); no new public items. fmt, clippy -D warnings, cargo test -q green (1105 passed).

VERDICT: accept
KANBAN-DONE F-08
