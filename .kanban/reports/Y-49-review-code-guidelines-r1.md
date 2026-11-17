# Y-49 review — code-guidelines r1

fmt --check and clippy --all-targets -D warnings: clean. No `#[allow]`, no dead code (`click` still used by other UAT files).

Findings (taste, non-blocking):
- tests/uat/support.rs:39-47 — `match` on `strip_suffix` yielding a bool; `text.strip_suffix(name).is_some_and(|marks| marks.chars().all(..))` is the idiomatic form and drops one nesting level.
- tests/uat/support.rs:240-250 — `click_row` walks the tree twice per poll (label, then value fallback); one pass is possible but the label-wins rule is documented and test-only. Leave.

VERDICT: accept

KANBAN-DONE Y-49
