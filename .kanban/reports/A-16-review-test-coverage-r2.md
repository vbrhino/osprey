# A-16 review: test-coverage r2

`cargo test -q` passes (1064 passed). r1 findings, checked against d8450a0:

- encode_non_ascii: fixed. `non_ascii_path_bytes_are_percent_encoded_and_the_rest_is_kept` asserts the exact `%D0%B8…` request line and that `/a%20b?x=1` is untouched.
- count body: fixed. The list_indices test asserts one `_search`, plus `"size":2` and `"field":"_index"`.
- limit == 0: fixed. `list_indices_sends_no_count_request_for_an_empty_cluster`.
- triple-quote edge cases: fixed. Two literals on one line, quotes and backslash inside, `\"\"\"` in a plain string, and an unterminated literal are all covered. The AC-shaped `multi\nline` test is separate.
- indented comment: fixed. `an_indented_comment_is_still_a_comment`.
- The fix introduced no new defect: the `serde_json::Value::from(..).to_string()`, `write!` and `remove` changes are behaviour-neutral and covered by the tests above.

VERDICT: accept

KANBAN-DONE A-16
