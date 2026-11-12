# F-02 review — test-coverage (r2)

Checked: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` clean (live tests ignored, judged by reading).

## r1 findings
- missing-indexes vacuous when empty — fixed: seeds a miss in a scratch DB, retries, `expect`s the row, asserts columns.
- create_index composition — fixed: asserts equality/inequality/included columns and the `([eq], [ineq]) INCLUDE ([payload])` tail.
- improvement ordering / engine_started — fixed: DESC window check, >0, `engine_started` present.
- waits benign list vacuous — fixed: runs WAITFOR, asserts it is in raw counters first; also asserts `wait_ms` DESC.
- delta-key — fixed: unit test `the_bundled_waits_script_diffs_by_wait_type`.
- locks count/GROUP BY/is_me — fixed: 3 locked rows → one RID/X/GRANT group with `locks = 3`; `is_me` 0 on the WAIT row, 1 on the reader's.
- open-transactions — fixed: started/age_s/last_statement present, `is_me = 1` via holder's own run, log-reuse set has ≥4 rows, none null.
- index-usage — fixed: unique index exempt, PK exempt, heap listed with `unused = 0`/`reads = 0`.
- `column_names` panic — fixed (empty-safe).

## New defects from the fixes
None blocking. Note (non-blocking): `hold_row_lock` creates the table only if absent, so a leftover 1-row table from an aborted run would make the `locks = 3` assertion fail until dropped; self-heals after the next successful cleanup.

VERDICT: accept

KANBAN-DONE F-02
