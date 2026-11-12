# F-03 implement — rework round 3

Commit `190623e`. Only file changed: `tests/live.rs`. Scripts unchanged.

## Findings addressed
- **Statement text untested** → new `top_queries_show_the_statement_of_their_query_hash`.
  - Frees cached plans of the marker statement (targeted `DBCC FREEPROCCACHE(plan_handle)` on a writable connection), then runs one marker statement in three batches: alone, behind a lead-in, before a trailer (same `query_hash`, different `sql_handle`/offsets).
  - Looks up the marker's `query_hash`, finds that row in both top-queries scripts, asserts `statement` equals the marker statement exactly (trimmed, trailing `;` stripped).
  - Checked against the pre-fix scripts (`c8f6898`, `MAX(sql_handle)` + `MAX(offsets)`): fails with `"marker' AS m, … ;\nSELECT 2 AS trailer"`. Passes on the current scripts. Freeing the plans first makes this deterministic: which batch a wrong pairing picks depends on the cached handles, and old runs' plans were masking it.
- **NULL `query_hash` spurious failure** in `top_queries_rank_…`: hashes collected as `Option<&str>`, so one NULL group counts as one distinct value; two NULL rows still fail (the script groups by hash, so it can return at most one).

## Also fixed
- `query_store_scripts_list_what_ran_when_query_store_is_on` was flaky (about 2 of 5 runs failed with an empty top list): the marker ran before Query Store, which turns on asynchronously, captured anything. The test now reruns the marker, flushes and rereads up to `DIAGNOSTIC_TRIES` times. 6/6 green after the change.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (no failures, clippy clean).
- Live on 14330: `cargo test --test live -- --ignored --test-threads=1` → 82 passed, 0 failed.

## Open
- Unreadable msdb still errors instead of returning `n/a` in database-properties (the r2 review marked it not blocking; it needs a decision on the script).
- Deadlocks 24 h window and the Query Store regression threshold (1 h vs 7 d) are still not asserted (accepted limitations in r2).

KANBAN-DONE F-03
