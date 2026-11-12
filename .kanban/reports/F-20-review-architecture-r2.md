# F-20 review — architecture (r2)

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (1201 passed).

## Previous findings
1. Search keeps running after the palette closes — fixed. `OpenHit`, Ctrl+P and Ctrl+Shift+F now call `cancel_everywhere()` (app.rs); Esc already emitted `CancelSearch`.
2. `OpenHit` on the wrong connection — fixed. `search_profile` holds the profile the search ran on and `OpenHit` uses it.
3. Silent fallback of "All databases" — fixed. The palette shows `NOT_LISTED` as a failure line.
4. Unbounded hits — fixed. Hits are truncated to `HIT_LIMIT` with a "narrow the text" notice, and the list scrolls.

## New defects from the fixes
None. The widened visibility (`find_ignoring_case`, `kind_name`) reuses existing code and adds no abstraction.

VERDICT: accept

KANBAN-DONE F-20
