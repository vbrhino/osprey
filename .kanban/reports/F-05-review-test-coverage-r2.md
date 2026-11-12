# F-05 review: test-coverage (r2)

All r1 findings are fixed (`cargo test -q` passes; fmt and clippy not run):

- Invented 400 body: `NO_UNASSIGNED` is now the real ES 9.5 body ("There are no unassigned shards in this cluster. Specify..."), and the matcher also accepts "unable to find any unassigned shards". Fixed.
- Live test missed the 400: `TestIndex` now sets `number_of_replicas: 0`, and `explain_on_a_green_cluster_is_one_message_row` asserts one `message` set with one row. Fixed. It depends on no other index on the cluster having replicas; it skips when the live server is absent.
- Worker wiring untested: `explain_without_unassigned_shards_ends_the_query_with_a_message` (src/es/worker.rs) runs in `cargo test` and checks the `ResultStarted`, `Rows` and `QueryDone` events, the message text and the request line. Moving the check after `success_json` would fail it. Fixed.
- Helper edge cases: the test now covers a trailing slash, a query string, a different 400 body, another route, status 200, and the cell text. Fixed.
- Loader test: `the_elasticsearch_scripts_request_what_the_card_names` parses each script and asserts paths, `format=json`, state, stats, settings and heap/disk columns. Fixed.
- Weak `total_rows > 0`: the live tests now assert columns (`state`, `docs.count`, `heap.percent`, `disk.used_percent`), two sets for Indices, and the three settings names in the second set. Fixed.
- Mixed concerns: split into four separate live tests. Fixed.

No new defect found in the changed code.

VERDICT: accept
KANBAN-DONE F-05
