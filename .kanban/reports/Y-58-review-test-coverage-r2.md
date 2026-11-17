# Y-58 review — test-coverage (r2)

Ran: clippy --all-targets -D warnings clean; `cargo test -q --example perf_load` 6/6 pass.

r1 findings:
1. summarize untested — fixed: `a_frame_line_reports_the_median_p95_and_max_of_its_sample` (n=20 even median 10.5, p95 19, max 20; n=1). Values are exact ranks; would fail on off-by-one.
2. `over` untested — fixed: `over_is_the_p95_against_the_budget` (all-late → true; one 100 ms outlier → false, max asserted 100). Catches flipped comparison and max-instead-of-p95.
3. knob parsing — fixed: single `positive()` used by PERF_RUNS/LINKS/TABS/PROFILES; test covers None, valid, 0, "x", "-3", "". PERF_LINKS=0 now errors.
4. tab_switch used TABS; idle_repaints mislabelled — fixed in code (`% tabs`, `links`/`tabs` in JSON). No test, but scenario's own in-run guard (tab shown) fails on a wrong index; acceptable for an example.
5. summary() — left untested, optional/low value; not a defect.
6. runner dispatch — fixed structurally: runner is a field of the SCENARIOS table, so a name without runner cannot compile. `perf_only_...` test now also asserts `wanted` (named non-default scenario runs; default run skips it), covering acceptance criterion 2.

New defects from the fix: none found.

VERDICT: accept
KANBAN-DONE Y-58
