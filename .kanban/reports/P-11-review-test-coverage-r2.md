# P-11 review — test-coverage, round 2

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib export` (11 passed). Delta `6f2273e..991115b`.

## Round-1 findings

- JSON with non-zero range start — fixed: `Some(1..3)` → `[{"n":"2"},{"n":"3"}]` kills the `row > 0` mutant.
- JSON key collision — fixed: `json_keys` takes the next free suffix via a `HashSet`; `json_keys_stay_distinct_when_a_suffix_is_already_taken` covers `v, v_2, v` → `v, v_2, v_3`.
- Streaming AC — fixed: `export_streams_row_by_row_into_the_writer` asserts the largest single write is one cell over 500 rows; a whole-output `String` fails it.
- CSV bare CR — fixed: `"a\rb"` → `"\"a\rb\""`.
- Markdown bare CR — fixed: `r\rs` → `r<br>s`.
- Header escaping — fixed: `headers_are_escaped_like_values` covers CSV, TSV and Markdown.

## New defects from the fix

None. INSERT prefix hoist and `br"<br>"` → `b"<br>"` are behaviour-neutral and stay covered by the existing INSERT and Markdown tests.

VERDICT: accept

KANBAN-DONE P-11
