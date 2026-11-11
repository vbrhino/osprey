# R-16 review — test-coverage, round 2

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean, `cargo test --lib es::worker` 18 pass.

Round-1 findings, all fixed in 4981e6e:

- `worker.rs:228` cancel between requests — `cancel_stops_the_script_before_the_next_request` holds request 1 and sets the flag before releasing it, so it is deterministic. It asserts `QueryFailed("cancelled")` and that no second request reaches the server. Removing the check fails it.
- `worker.rs:419` body limit — `a_response_over_the_limit_fails_the_query` sends `BODY_LIMIT + 1` bytes and asserts `TOO_LARGE`. Dropping `.limit` or the error mapping fails it. The fake server now ignores the write error when the client closes early. That is correct, not a defect.
- `worker.rs:477-486` `cat_as_json` branches — `cat_paths_get_format_json_only_when_they_name_none` covers both untested branches:
  - no query string → `?format=json`
  - an existing `format=yaml` stays unchanged
- `worker.rs:222` `allow_write` — `allow_write_sends_a_write_on_a_read_only_profile` runs in normal `cargo test`. It asserts that the `DELETE` goes out and ends in `QueryDone`.

No new defects introduced.

VERDICT: accept
KANBAN-DONE R-16
