# U-05 review — test-coverage (r2)

Re-review of r1 findings; `cargo test -q` passes (1440 passed).

- sql_respan equivalence — fixed: `relexing_after_an_edit_equals_lexing_the_new_text` compares against `sql_spans` over 16 pairs (newline insert/delete, block comment, string, `--`, multi-byte, both ends, empty, identical).
- Edit::between — fixed: `an_edit_is_the_unshared_middle_of_both_texts` (overlap, delete, multi-byte, identical).
- lay_out reuse — fixed: `an_edit_keeps_the_galleys_of_the_lines_around_it` uses `Arc::ptr_eq` for lines above/below an in-line edit and a line delete; `a_new_wrap_width_lays_out_every_line_again` covers the wrap change.
- Block-comment test — fixed: keys typed one at a time, lines above/below checked, open and close.
- color_of / concat equivalence — fixed: `the_joined_galley_equals_a_direct_layout` compares rows, rect and cursor pos (wrapped, trailing newline, empty).
- Perf ACs remain in `examples/perf_frames.rs` per the card.

No new defect found. Minor, not blocking: the comment on `a_new_wrap_width_lays_out_every_line_again` mentions "other engines highlight in full" but the test does not exercise a non-Mssql kind.

VERDICT: accept

KANBAN-DONE U-05
