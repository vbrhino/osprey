# Y-43 review r1 — test-coverage

`cargo test -q` passes. Live tests are `#[ignore]` and were not run.

Findings:

1. `tests/live_redis.rs` (a_folder_of_four_hundred_and_fifty_hashes…) + `src/kv/worker.rs` (`read_folder`) — AC3 says "200 HSCANs in 4 pipelines". Nothing asserts the 4. The live test counts 200 `HSCAN`s and no other command. The worker test packs one 50-key batch. The UI test checks 200 keys sent. Delete the `chunks(FOLDER_BATCH)` and send one 200-command pipeline, or 200 single commands, and every test still passes. Missing: a test of the chunking, e.g. the proxy recording batch boundaries or a split of 450 keys into 4 batches of 50. Also a seam-extraction test of `read_folder` or its batch split.

2. `src/ui/key_tree.rs` (test `a_folder_of_hashes_offers_the_table…`) — AC2 is "a folder with a string key in it offers no `Open as table`". The test only right-clicks `config`, which holds a string and no hash. A `only_hashes` that checks `any` hash instead of `all` passes. The mixed folder is never tested, though the fixture has one: `shop` holds hashes and a string. Right-click `shop 3` and assert no entry.

3. `src/kv/worker.rs` (`folder_pipeline`, `ignore_errors()`) — no worker or live test with a non-hash or missing key in the folder. `folder_table` is unit-tested on a synthetic `refused` reply. Whether a WRONGTYPE slot keeps its own row and not the whole table is the `ignore_errors` call. Drop that line and nothing fails. Add a live test: a folder with a string key beside hashes yields a row per key and `QueryDone`.

4. `src/kv/worker.rs` (`read_folder` cancel path, error path, `reopens`/`failure_of` entries for `FolderTable`) — only the "not connected" arm is tested. Cancel before a batch, a failed pipeline giving `QueryFailed`, and a lost connection triggering reopen are untested. Remove `FolderTable` from `reopens` or flip the cancel check and nothing fails.

5. `src/kv/reply.rs` (`folder_table`, `fields.len() > FOLDER_FIELDS`) — the boundary is untested. Only 130 fields (cut) and a few (not cut) are covered. A hash of exactly 100 fields with cursor 0 must show no `…`; `>` mutated to `>=` survives. Add that case.

6. `src/ui/tabs.rs` (`Tabs::open_folder` reuse branch) — "a tab that already shows the folder keeps the rows it read" is untested: a second `Open as table` on the same folder. Nor is it clear that `open_folder_tab` re-reads, which keeps stale `keys`/`total` in the tab. Add a test: open twice, one tab, and the keys/total/status of the second open.

7. `src/ui/app/view.rs` (`open:` column guard `slot == Set(0) && folder_tab().is_some()`) — only the positive case is exercised (`folder_tabs.rs` click test). Drop `folder_tab().is_some()` and a user's free query with a column named `key` turns into links; no test fails. Add a negative test in the app, not only the grid.

8. `src/ui/key_tree.rs` (`folder_keys`) — an empty folder, or one not loaded, returns early in `open_folder_tab` without sending. Untested; low value, optional.

9. `tests/live_redis.rs` (a_folder_of_hashes_opens_as_one_table) — AC1 assertions match. `rows == keys` compares to the scan order, not sorted key order. The "in key order" claim is only covered by the UI test. Minor.

VERDICT: rework

KANBAN-DONE Y-43
