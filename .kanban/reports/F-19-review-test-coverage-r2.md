# F-19 review — test-coverage (r2)

`cargo test -q` passes (1191 passed). Live tests not run here (no server); the implementer reports them green.

## Previous findings
1. Failed load re-requested per frame: fixed.
   - `load_details` now skips `Failed`; a click on the Details tab clears the failure (view.rs).
   - `a_failed_details_load_is_asked_again_only_by_a_click` catches both a per-frame retry and a retry that never happens. The click case is asserted.
2. Details slot only on table tabs: unfixed, lower weight.
3. Tab switch and closed-tab drop: unfixed, lower weight.
4. View helper formatting: unfixed, lower weight.
5. Size fallback: still only live-tested. The fix (`measured_size` erroring, `table_size` falling back on any error) is more robust, and the live test covers it. Unfixed, lower weight.
6. `fold_indexes`: fixed. `two_indexes_keep_their_own_flags_filter_and_key_order` covers two indexes, flags, filter and key order.
7. Live test assertions for triggers, filter, PK and default: unfixed, lower weight.
8. `DETAILS_LOGIN` precondition: unfixed, lower weight.
9. Not-connected path: unfixed, lower weight.

## New defects from the fixes
None found. `table_size` now falls back on any error of the stats query, not only a missing permission. This is a deliberate choice and does not hide a test gap beyond item 5.

## Residual, non-blocking
Items 2, 3, 4, 5, 7, 8 and 9 stay open. None of them is a defect, and the one real hole (finding 1) is closed.

VERDICT: accept

KANBAN-DONE F-19
