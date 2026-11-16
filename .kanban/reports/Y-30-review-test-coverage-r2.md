# Y-30 review — test-coverage (r2)

`cargo fmt --check` clean; `cargo test -q`: all pass (1711 lib tests).

r1 findings, against commit e5e1230:

1. width re-sample — fixed: `a_format_switch_resamples_the_widths_of_the_grid_on_screen` asserts `app.widths[0][0]` grows after the switch (without the `clear()` it would not).
2. `column_widths` with formats — fixed: `a_width_measures_the_formatted_text_and_the_text_drawn_for_null` (9 vs 7; `∅` = 1).
3. single cell and row copy — fixed: `a_single_cell_copies_…` runs over all three `NullDisplay` values; `the_row_copy_uses_the_formats_and_row_tsv_follows_them` covers Ctrl+Shift+C and `row_tsv`. `copy_menu` stays untested, but it shares `picked_text` with the Ctrl+C path (taste, not raised).
4. `Empty` — fixed: drawn (grid test + menu test) and copied (single-cell loop).
5. format independence — fixed: `a_number_format_leaves_dates_alone_and_a_date_format_leaves_numbers_alone`.
6. grouping edges — fixed (`123456`, `100000`, `-0.5`, `0.5`, `1234.`, Comma negative). The `1234.` case also drove a code fix (`!fraction.is_empty()`).
7. `day()` malformed — fixed: the slicing is now byte-based and the test feeds `""`, `"2026"`, `"2026-11"`, `"abc"`, `"2026-11-1é"`, `"0001-01-01"`.
8. `ColumnType::parse` — fixed: table test over all SQL Server and ES names; the duplicate assert is gone.
9. real text shapes — fixed: the datetime, smalldatetime and datetimeoffset strings match what `model::cell` writes; ES `T…Z` case added.
10. guard with Dot — fixed: `the_plain_copy_groups_a_negative_number_and_never_guards_a_number` asserts `-1.234` and an unguarded `-1234` text cell.
11. settings fallback — fixed for `dates` and `null`.
12. perf — unchanged: `perf_frames.rs` has no non-default case and no bench numbers are recorded in the diff. Judged acceptable last round if the release bench ran. Check `Y-30-verify.log` / the card, not a test defect.

No new defects. Residual, not blocking: in `a_width_measures_…`, the `Empty` assert (1.0) cannot tell "0 chars" from "1 char" because the header `n` is 1 char wide. A header longer than the NULL text would pin it.

VERDICT: accept

KANBAN-DONE Y-30
