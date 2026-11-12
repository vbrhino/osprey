# F-13 review — test-coverage (r2)

`cargo test -q`: all pass (1127 lib tests).

Previous findings:
1. multi-column block — fixed: `a_block_spans_its_rows_and_columns` (3x3, 2x2 block, distinct powers of two).
2. reversed corners — fixed in the app path: `the_status_line_shows_the_block_after_its_thread_answers` selects (2,1)->(0,1) and (2,1)->(1,0) and asserts exact text. `in_block` still has no direct test (highlight only); not blocking.
3. stale answer — fixed: `an_answer_for_a_replaced_block_is_dropped`; late old answer would overwrite and break the exact-text assert (timing-dependent, but fails in the broken case).
4. recompute on change — sort covered by `sorting_recomputes_the_block`; `query_id` in `Asking` still untested; not blocking.
5. tab/slot hiding — fixed (slot switch asserts `None`).
6. number edge cases — fixed: negatives, padding, early text, exact `describe` string incl. min/max, distinct in mixed case.
7. arrows with a block — fixed: `arrows_with_a_block_start_from_the_right_corner` (Shift from far corner, plain arrow from selected cell).
8. off-UI-thread — covered: first frame asserts "computing…" before the thread answers.

New defects from the fix: none. Refactors (`sorted` match, `arrow_move` base, `write!`) are behaviour-neutral and covered.

VERDICT: accept

KANBAN-DONE F-13
