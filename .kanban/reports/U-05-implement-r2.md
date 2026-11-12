# U-05 implement r2

## Changed (`src/ui/editor.rs`)
- Fix: a blank line laid out by `lay_out` got no section, so its row was shorter than egui's own layout; `colored_job` now gives an empty line one empty plain section. Found by the new equivalence test.
- Tests added:
  - `relexing_after_an_edit_equals_lexing_the_new_text`: 16 (old, new) pairs, `sql_respan` == `sql_spans` (newline insert/delete, strings, `--`, comments, ends, multi-byte, empty).
  - `an_edit_is_the_unshared_middle_of_both_texts`: `Edit::between` overlap, multi-byte, identical.
  - `an_edit_keeps_the_galleys_of_the_lines_around_it`: `Arc::ptr_eq` for untouched lines, also after a line is deleted.
  - `the_joined_galley_equals_a_direct_layout`: rows, rect, cursor position; wrapped, blank line, trailing newline, empty.
  - `a_new_wrap_width_lays_out_every_line_again`.
- Block-comment test now types `/` `*` and `*` `/` one key per frame and also checks the line above the edit.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1440 lib tests).
Perf: `editor_type_50k` p95 3.2 ms (was 88.6 before U-05), `editor_type_5k` 0.2, `editor_scroll_50k` 0.2.

## Open
- Not covered: non-Mssql kind path and `color_of` on wrapped/multi-byte text.
- Block-comment-opening edit re-lexes to end of buffer; Redis/console re-lex in full.

KANBAN-DONE U-05
