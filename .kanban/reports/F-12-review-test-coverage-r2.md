# F-12 review — test-coverage (r2)

Ran: fmt clean, clippy `-D warnings` clean, `cargo test` 1112 passed.

## r1 findings

1. Fixed. `smallmoney` added to `NUMERIC_TYPES`. `exactly_the_numeric_types_are_bare` covers all 10 numeric names bare, and `bit`, `datetime`, `varchar`, `nvarchar`, `uniqueidentifier` quoted.
2. Fixed. `markdown_and_json_follow_the_display_order_and_keep_null` pins exact output with `order` `[1,0]` and a NULL cell. It would fail on swapped formats or a dropped order.
3. Fixed. `an_in_list_follows_the_display_order_and_only_its_rows` covers `order` `[2,0]` on a 3-row set (reordered, and shorter than the set). `an_empty_set_gives_a_valid_list` pins `IN (NULL)`.
4. Fixed. The INSERT test now has `o'neil` and a column named `a]b`, with exact output.
5. Fixed.
   - `copy_as_above_the_guard_copies_nothing_and_says_why` covers the row guard.
   - `copy_as_in_list_reads_the_clicked_column` clears a stale `copy_error`.
   - `copy_as_insert_names_the_table_of_the_query` covers the table plumbing.
   - `copy_set` and `copy_set_as` now share `copy_text_of`, so the guard is tested once for both.
6. Fixed. The timing assertion is replaced by a structural check on 100 000 cells (INSERT line count and last row, `IN` list ends), covering the INSERT path.
7. Not fixed: no test that a `Copy as` click yields `GridAction::CopyAs { kind, col }`. This is `show_grid` menu drawing, which the brief exempts. The dispatch is one line, and the clicked-column behaviour is covered at app level. Waived, not a defect.

## New defects from the fixes

None found. The new `None` path of `copy_as` (`exported` failing → "the set is not on the clipboard") is untested. It is an unreachable-in-practice error branch and not worth a rework.

VERDICT: accept

KANBAN-DONE F-12
