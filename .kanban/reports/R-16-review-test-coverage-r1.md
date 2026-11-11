# R-16 review — test-coverage, round 1

Ran `cargo test --lib es::` (91 pass) and `--test live_es` (6 ignored, no env). Protocol tests cover every `from_conn` criterion, `Debug` included. Findings:

- `src/es/worker.rs:228` — **the cancel check between requests has no test.** `execute_clears_the_cancel_flag_before_it_starts` covers only the reset at line 148, and it runs on a worker with no cluster, so the loop never runs. Delete the `if uplink.cancel.load(..)` block and every test still passes. This is an AC item: a cancelled multi-request script would keep sending requests, writes included. Fix: give `fake_cluster` a gate that holds the first answer, set `worker.cancel` while it waits, then assert the script ends in `QueryFailed { message: "cancelled" }` and the second request never reaches `seen`.
- `src/es/worker.rs:419` — **the 64 MiB limit has no test.** Map `BodyExceedsLimit` to `other.to_string()`, or drop `.limit(BODY_LIMIT)`, and nothing fails. This is an AC item, and its user-facing message `TOO_LARGE` goes unchecked. Fix: have the fake cluster send `BODY_LIMIT + 1` bytes (a cheap write on loopback) and assert `QueryFailed { message == TOO_LARGE }`.
- `src/es/worker.rs:477-486` — **two of the three `cat_as_json` branches have no test.** Only `?v` → `&format=json` is checked. Untested:
  - A `_cat` path with no query string (`?format=json` branch).
  - A path that already names `format` (must stay unchanged).
  
  A bug that always appends `&format=json`, or that adds a second `format` to `?format=txt`, would pass. The AC says explicitly "when the query has no `format`". Fix: add both cases to `execute_shapes_every_response_and_counts_all_rows`, or as a request-line assertion in a small extra test.
- `src/es/worker.rs:222` — **`allow_write` is only tested in `#[ignore]` live tests** (`allow_write_lets_one_post_through`). Normal `cargo test` never runs it. A regression to `let guarded = open.config.read_only;` passes CI. Fix: add a sibling of `read_only_refuses_a_write_and_skips_the_rest` with `allow_write: true` that asserts the `DELETE` reaches `seen` and the query ends in `QueryDone`.

VERDICT: rework
KANBAN-DONE R-16
