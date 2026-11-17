# Y-43 — A Redis folder of hashes as one table

You implement card Y-43 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-43-*.md`. Nothing else on the
board concerns you.

## Goal
RX1 (on demand only: nothing is read until the menu is used).

- Live Redis: `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!'`
  (`tests/live_redis.rs`, `--ignored`). Fixture keys `shop:*` from `examples/seed_fixtures.rs`.

## Boundaries
`src/ui/key_tree.rs`, `src/kv/*`, `src/ui/app/*`, `tests/live_redis.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# Y-43 review — code-guidelines (r1)

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. No `#[allow]`, no dead code found. I did not run `cargo test`.

## Findings

1. src/ui/key_tree.rs:~443 — `only_hashes(scans, prefix)` runs in `show_node` on every frame for every visible folder header. It calls `source()` (iterates all scans via `covering`), then walks every loaded key under the prefix. For an all-hash folder `under.all(..)` never short-circuits, so one frame costs O(loaded keys) per visible folder (up to ~100k keys). egui repaints continuously on hover or scroll. Move the check inside the `context_menu` closure, which runs only while the menu is open, and keep the header cheap. Hot path.

2. src/ui/key_tree.rs:~196 vs ~490 — `folder_keys` and `only_hashes` repeat the same `source(..)` + `Loaded::Ready` + `starts_with(prefix)` filter. Factor one iterator helper, e.g. `fn under<'a>(scans, prefix) -> impl Iterator<Item=&'a Item>`. `only_hashes` and `folder_keys` then share one definition of "the keys of this folder", so they cannot drift.

3. src/kv/reply.rs:~740 (`folder_table`) — `let cut = cut[row];` shadows the `cut: Vec<bool>` it indexes, inside the loop that uses it. Rename the per-row value (`row_cut`) or the vec (`cut_rows`).

4. src/kv/reply.rs:~724-745 (`folder_table`) — per-cell `fields.iter().find(..)` with `names.contains(..)` for the union. Cost is O(rows × cols × fields), about 200 × 100 × 100 = 2M comparisons at the caps. It is bounded, so only a nit. A `HashMap<&str, Option<&Value>>` per hash, or one `IndexMap`, would make it linear. `text_of(&pair[0])` also allocates a `String` per field; `names.push(name.clone())` clones it again. Borrow where the reply allows.

5. src/ui/app/panels.rs:~362 (`open_folder_tab`) — `keys.into_iter().take(FOLDER_KEYS).collect()` copies a `Vec` that is cut at the same bound in `read_folder` (worker) and by `FolderTab`'s docs. This is double truncation with `FOLDER_KEYS` imported into the UI just for it. `keys.truncate(FOLDER_KEYS)` after taking `total` avoids the second `Vec`.

6. src/ui/app/panels.rs:~368 (`open_folder_tab`) — when a tab for the folder already exists, `Tabs::open_folder` is documented to keep the rows it read, yet `read_folder` is called unconditionally. It re-reads with the old `keys` and calls `clear_results()`, which discards them. Either skip the read on reuse, or fix the docs and refresh the keys. Doc and behaviour disagree.

7. src/ui/key_tree.rs tests (~607) — `_ => None` in `tables()` hides future `KeyTreeAction` variants. The neighbouring `opened()` matches variants explicitly. Match `Open | Send` explicitly for consistency.

## Notes (no action)

- `end_folder` duplicates the `Ended` mapping of the other readers (worker.rs ~322, ~350, ~372, ~711). A shared helper could replace them. Only worth doing if it is cheap.
- The reorder of the `use super::{..}` blocks in reply.rs tests is churn, not a defect.





### test-coverage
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




