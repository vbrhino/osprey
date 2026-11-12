# F-09 review — code-guidelines (r2)

Checks: fmt, clippy -D warnings, tests (1129 pass) all clean.

r1 findings:
- documents never pruned — fixed: `forget_closed_plans` + `Tabs::ids`, called per frame.
- `save_plan_to` clone — fixed: borrows, error collected, set after loop.
- `decode` double copy / odd UTF-16 byte — fixed: `Cow<str>` borrowed for UTF-8; odd trailing byte rejected.
- `show_plans` extra copy — fixed: takes `Vec<String>`, `into_bytes`, no copy.
- Dialog comment vs tests — fixed: tests now replace the dialogs (tests/plan.rs:879-893).
- `show_menu` blank line — fixed.

No new defects in the changed code.

VERDICT: accept
KANBAN-DONE F-09
