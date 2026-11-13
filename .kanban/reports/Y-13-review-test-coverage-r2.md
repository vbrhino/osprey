# Y-13 review r2 — test-coverage

- F1 fixed: `marks_are_detected_as_raw_char_and_lowercase_escape` covers raw char and ``; each fails if its branch breaks.
- F2 fixed: `write_value` strips via `unmarked` on the nested path; `nested_data_cells_drop_the_match_markers` asserts `["ab"]`.
- F3 was optional; not required.
- No new defect from the fix. cargo test -q green.

VERDICT: accept
KANBAN-DONE Y-13
