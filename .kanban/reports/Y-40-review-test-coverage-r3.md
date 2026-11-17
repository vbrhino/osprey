# Y-40 review — test-coverage, round 3

Commit since r2: 7f5a7a0. fmt, clippy -D warnings and `cargo test` are green (1867 passed).

## r1 findings

1. Fixed. `a_json_cell_shown_over_ten_frames_is_parsed_once` uses a 2 000-item document under the cap, asserts `Kind::Json` and `Arc::ptr_eq` over 10 frames. A per-frame re-parse fails it.
2. Fixed. `a_dragged_pane_saves_the_width_it_was_dragged_to` drags the separator and asserts the width grew by more than 60 px and that the store holds the dragged width.
3. Fixed. `a_cut_inside_a_multibyte_character_keeps_the_text_whole` puts `é` across the cap and asserts the cut backs off, the kind stays `Text` and the value is truncated.
4. Fixed. `the_same_cell_with_other_bytes_is_read_again` covers same id with other bytes and with another length.
5. Fixed. `copy_puts_the_whole_value_on_the_clipboard` copies a 3 MiB value and checks the full length reaches the clipboard.
6. Fixed. `the_pane_says_so_while_no_cell_is_picked` and `a_tab_that_is_no_key_draws_no_pane`.
7. Fixed. `only_an_object_or_an_array_is_a_document` covers `[oops`, `{`, `"x"`, `7`, `true`, and leading whitespace.
8-11. Low priority, not raised.

## New defects from the fix

None. The added `an_object_over_the_cap_draws_a_thousand_fields_and_names_the_rest` asserts exactly 1 000 rows plus the "… 500 more fields" line, so it would catch a missing or wrong cap.

VERDICT: accept

KANBAN-DONE Y-40
