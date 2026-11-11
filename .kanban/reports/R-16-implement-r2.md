# R-16 implement r2

Commit: `R-16: worker tests for cancel, body limit, _cat format, allow_write` (on top of `27cab0e`).

## Files

| file | change |
|---|---|
| `src/es/worker.rs` (tests only) | `fake_cluster_holding(answers, hold)`: holds the answer to request `n` until released; `fake_cluster` delegates with no hold. Reply written as head + body, write errors ignored (client may stop reading at the body limit). Four new tests below. No production code changed. |

## Findings addressed (test-coverage r1)

| finding | test | mutation that now fails it |
|---|---|---|
| cancel check between requests | `cancel_stops_the_script_before_the_next_request`: first request held, cancel set, released → `QueryFailed "cancelled"`, second request never reaches the server | `if false && uplink.cancel.load(..)` |
| 64 MiB limit | `a_response_over_the_limit_fails_the_query`: `BODY_LIMIT + 1` bytes → `QueryFailed { message == TOO_LARGE }` | dropping the `BodyExceedsLimit → TOO_LARGE` arm |
| `cat_as_json` branches | `cat_paths_get_format_json_only_when_they_name_none`: `_cat/health` → `?format=json`; `_cat/nodes?v&format=yaml` unchanged | `?`→`&` in the no-query branch; appending on the has-format branch |
| `allow_write` outside live tests | `allow_write_sends_a_write_on_a_read_only_profile`: read-only + `allow_write: true` → `DELETE /orders` reaches the server, `QueryDone` | `let guarded = open.config.read_only;` |

Each mutation was applied, run (`cargo test --lib es::worker`) and reverted; each failed exactly its test.

## Verification

- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green: clippy clean; lib 940 passed / 0 failed / 5 ignored; every other target passed.
- `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD=… cargo test --test live_es -- --ignored` — 6 passed.

## Left open

- Nothing from this round. The r1 notes still stand (`src/ui/session.rs` arm outside the boundary; alias grouping and field dedup choices).

KANBAN-DONE R-16
