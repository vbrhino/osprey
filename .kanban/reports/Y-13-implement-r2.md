# Y-13 implement r2 (review rework)

Changed `src/es/reply.rs` only:
- `write_value` reuses `model::result::unmarked` for strings and for nested JSON (arrays/objects) text
- tests: `nested_data_cells_drop_the_match_markers`, `marks_are_detected_as_raw_char_and_lowercase_escape`

Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1557 passed).
Open: nothing (`asks_marks` format! allocation left, taste only).

KANBAN-DONE Y-13
