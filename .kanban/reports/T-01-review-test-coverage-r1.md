# T-01 review — test-coverage (r1)

Checked: reverted `.truncate()` in a scratch copy → `a_long_query_ends_left_of_the_run_count` fails (preview 49..491.9 vs count at 217). At HEAD it passes. Hover assertion (`get_by_label(&sql)`, exact full SQL) would fail if the tooltip showed the preview.

Findings:
- src/ui/history.rs:~246 — age label (`relative_time`) is not asserted clear of the preview; only the run count is. Moving the age label back outside the right-to-left group would pass. Minor; AC names only the run-count label.
- tests/uat/sql.rs:~307 — UAT test only takes a shot (`#[ignore]`, no assertion); the "no overlap" AC is verified by eye. Acceptable per AC 3.

No blocking gaps: AC1 and AC2 are covered by a test that fails without the fix.

VERDICT: accept
KANBAN-DONE T-01
