# Y-27 review — architecture (r2, re-review)

fmt, clippy -D warnings, tests (1669) green.

## r1 findings
1. "Script as" not touching — FIXED. `show_script` touches on `ScriptSubject::Table` only, routines skipped, touch after the script succeeded. Tests added in tests/recents.rs.
2. `sync_active_tab()` side effect on palette path — left as is (flagged as taste in r1, consistent with the `Definition` arm); not a defect.

## New defect from the fix
- src/ui/explorer.rs:~1366 `age_text` — the commit removed `.max(0)`, but the doc says "a store clock ahead of this one reads as `today`". `saturating_sub` does not clamp negatives: if `then_ms` is ≥ 2 days ahead of `now_ms`, `days` is negative and the arm `days => format!("{days} d")` prints e.g. `-2 d`. (Under one day ahead, integer division truncates to 0 → `today`, so only the multi-day skew breaks.) Doc and behaviour disagree. Fix: restore `.max(0)` (or `days if days <= 0`), and add a test for a then-moment 3 days ahead.

Other r2 changes (shared `DAY_MS` via `pub(crate)` in ui/history.rs, `Cow` return, `clone` removal in `touch_recent`, tie-break test) are fine; the one-line visibility change in history.rs is a reuse, not scope creep.

VERDICT: rework
KANBAN-DONE Y-27
