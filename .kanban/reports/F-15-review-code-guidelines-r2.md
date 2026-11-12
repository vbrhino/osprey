# F-15 review — code-guidelines (r2)

fmt, clippy -D warnings, cargo test: clean.

r1 findings:
- messages.rs:41 per-frame parse — fixed. `file_messages` parses once into `tab.statistics`; `show_messages` takes `Option<&StatsSummary>`.
- statistics.rs:76 `counter` String allocation — fixed. Works on `&str` slices.
- statistics.rs:50 `found` flag — taste, unchanged, accepted.
- gate.rs:126 weakened assertion — justified. `show_editor_bar` now always draws the `IO/Time` checkbox, so `texts(..).is_empty()` can no longer hold; the name check on OVERRIDE keeps the intent.

New defects from the fixes: none.

VERDICT: accept

KANBAN-DONE F-15
