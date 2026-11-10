# P-22 review: test-coverage (r1)

`cargo test -q` passes.

## Findings

- src/store/tabs.rs:112 (tests module) — no test for "in one transaction". Replace `unchecked_transaction()` with plain `execute` calls and all four tests still pass. A failure mid-save would then leave the old tabs deleted and the new ones half written. Why it matters: this is the one explicit atomicity criterion. Fix: a test that creates a `BEFORE INSERT ON tabs` trigger with `RAISE(ABORT)` on a chosen title. Save `[ok, bad]` over existing rows, assert `save_tabs` returns `Err`, then assert `rows()` still holds the previous tabs.

## Checked, no finding

- Replace semantics: `save_tabs_replaces_the_tabs_saved_before`. It fails if the DELETE is dropped.
- Positions 0..n in order: `save_tabs_numbers_its_rows_from_zero_in_the_given_order`. It fails on a 1-based or gapped numbering.
- `tabs()` by position: `tabs_returns_the_saved_tabs_by_position`. Rows are inserted out of position order and with titles that sort differently, so it fails on ordering by rowid or by title.
- Empty list clears: `saving_an_empty_list_clears_the_saved_tabs`.
- A title/sql swap in `row_to_tab` or in the INSERT is caught by the assertions that compare `tabs()` with the saved values.

VERDICT: rework

KANBAN-DONE P-22
