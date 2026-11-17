# Y-43 — A Redis folder of hashes as one table — implement r2

Branch `kanban/Y-43`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-43`. Round 2 fixes the r1 review
findings; the r1 feature work is untouched.

Commits on top of `9c36605` (r1 head):

| commit | step |
| --- | --- |
| `94f4696` | the tree settles its hash folders once per scan answer |
| `5f078c4` | one named seam for what a folder table reads, and its boundary tests |
| `e2f9625` | a folder tab is put over with what the tree lists, and its links stay its own |
| `92775d4` | live tests for a folder read that meets a non-hash, a cancel and a dropped connection |
| `cb6f4b2` | one place says what a finished query means for the connection |

## What changed, and which finding it answers

### `src/ui/key_tree.rs`

| finding | change |
| --- | --- |
| guidelines 1 (hot path) | `only_hashes` no longer runs per folder per frame. The tree keeps `hash_folders: HashSet<String>` — the folders whose loaded keys are all hashes — filled where a level's children are cut (once per scan answer, the same place `listed` is rebuilt) and cleared with it in `store` and `reset`. `show_node` reads `frame.hash_folders.contains(prefix)`: one set lookup per drawn header. The context menu is still only attached for a folder that has the entry, so no empty popup appears. |
| guidelines 2 (drift) | one `fn under(scans, prefix) -> impl Iterator<Item = &Item>` is "the keys of this folder"; `folder_keys` and `only_hashes` both read it. |
| guidelines 7 (`_ => None`) | `tables()` matches `Open(_) \| Send(_) => None` explicitly, like `opened()`. |
| coverage 2 (mixed folder) | the existing test now also right-clicks `shop 3` — hashes beside a string — and asserts no entry. |

### `src/kv/reply.rs`

| finding | change |
| --- | --- |
| coverage 1 (the 4 pipelines) | new seam `pub fn folder_batches(keys) -> Vec<&[String]>`: at most `FOLDER_KEYS` keys, in the order given, cut into batches of at most `FOLDER_BATCH`. One place holds both caps. |
| guidelines 3 (shadowing) | `cut: Vec<bool>` → `row_cut`, the per-row value stays `cut`. |
| guidelines 4 (per-cell cost) | the union of field names is built once with a `HashSet<&str>` and borrows the names (no second `String` clone); each row looks its cells up in a `HashMap<&str, Option<&Value>>` instead of scanning the hash's fields per column. |
| coverage 5 (boundary) | the cut test now carries a third hash of exactly `FOLDER_FIELDS` fields with cursor 0: its mark cell must be empty. |

New test: `a_folder_of_four_hundred_and_fifty_keys_is_read_in_four_batches_of_fifty` — 450 keys become
`[50, 50, 50, 50]`, `FOLDER_KEYS` keys in total, starting at the first key given; a folder smaller than a
batch is one batch.

### `src/kv/worker.rs`

- `read_folder` iterates `folder_batches(keys)` instead of capping and chunking inline, and builds the
  table from `&keys[..replies.len()]` — one reply per key the read covered.
- guidelines note (shared `Ended` mapping): the three identical `match ended { … }` arms in `handle`
  became `carry_on(ended, slot)`. Behaviour unchanged.
- `FOLDER_BATCH` moved to the test module's imports (only the test uses it now).

### `src/ui/tabs.rs`, `src/ui/app/panels.rs`

| finding | change |
| --- | --- |
| guidelines 6 / coverage 6 (doc vs behaviour) | a second `Open as table` on the same folder puts the existing tab over: its `keys`, `total` and its console line are replaced with what the tree lists now, and the read runs again — which is the only refresh path a folder tab has, since the refresh menu skips it. The doc now says that. New `Tab::folder_tab_mut()`. |
| guidelines 5 (double truncation) | `open_folder_tab` does `keys.truncate(FOLDER_KEYS)` after taking `total`; no second `Vec`. |

New test in `tabs.rs`: `open_folder_reuses_its_tab_and_puts_it_over_with_the_keys_it_is_given` — one tab
per connection and folder, and the second open's keys, total and console line.

### `src/ui/app/tests/folder_tabs.rs`

coverage 7: `a_key_column_in_a_run_that_is_not_a_folder_table_leads_nowhere` — a Redis run whose reply
carries a column named `key`; clicking that cell sends no `ReadKey`.

### `tests/live_redis.rs`

| finding | test |
| --- | --- |
| coverage 3 (`ignore_errors`) | `a_folder_table_keeps_a_key_that_is_no_hash` — two hashes and a `SET` key in one folder: columns `key name city`, three rows, the string key's fields `<nil>`, the hashes read whole, `QueryDone`. |
| coverage 4 (cancel) | `a_cancelled_folder_read_reports_cancelled_and_stops_reading` — 450 hashes, a thread holding the cancel flag up while the read runs: the tab is told `cancelled` and fewer than `FOLDER_KEYS` `HSCAN`s reached the server. |
| coverage 4 (reopen, failed pipeline) | `a_folder_read_on_a_dropped_connection_marks_it_lost_and_the_next_one_reopens_it` — the failed pipeline answers `QueryFailed` ending in "the connection was lost, reconnecting on the next run"; after the proxy revives, the next folder read is `[Connected, ContextChanged, …, QueryDone]`. |
| coverage 9 (key order) | `a_folder_of_hashes_opens_as_one_table` now sends the fixture keys sorted and reversed, so `rows == keys` says the read keeps the order the folder gave them (the tree's order), not "the scan happened to answer in order". |

## Mutation checks run (each new test aimed at one)

| mutation | caught by |
| --- | --- |
| `only_hashes` `all` → `any` | the key_tree test (mixed `shop` folder) |
| `chunks(FOLDER_BATCH)` → `chunks(FOLDER_KEYS)` | the 450-keys batch test (`left: [200]`, `right: [50, 50, 50, 50]`) |
| drop `folder_tab().is_some()` from the grid's `open` guard | the app negative test |
| delete the cancel check in `read_folder` | the cancel live test (query no longer fails) |
| drop `FolderTable` from `reopens` | the reopen live test (`"not connected"`) |
| delete `pipeline.ignore_errors()` | the non-hash live test |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
- `cargo fmt --check`: clean. `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: 1951 passed / 0 failed / 6 ignored in the lib (r1: 1948), plus 3, 4, 2, 7, 16 passed in
  the other suites; the live suites are `#[ignore]`d there. The release-only sort perf test is one of the
  ignored ones in a debug build — not touched.

Live servers, fixtures seeded (`cargo run --example seed_fixtures` for MSSQL, Redis and ES):

```
… REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live_redis -- --ignored --test-threads=1
```
→ 51 passed, 0 failed (r1: 48; +3 new).

```
… MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live -- --ignored --test-threads=1
```
→ 108 passed, 0 failed.

UAT, all engines in the environment: 14 passed, 0 failed, 4 filtered out (Pulsar env not named as the
suite expects — pre-existing, unrelated).

## Left open

- **The "4 pipelines" on the wire.** The split into 4 batches of 50 is asserted at the seam
  (`folder_batches`) and one batch is asserted to be one packed request (`one_batch_of_a_folder_table_
  goes_out_as_one_pipeline_of_bounded_hash_reads`); the live test counts the 200 `HSCAN`s and asserts
  nothing else was sent. The recording proxy cannot see pipeline boundaries on the wire without a timing
  assumption, so the round-trip count itself is not asserted live.
- **The cancel live test is a margin, not a construction.** The worker clears the cancel flag when the
  read starts, so the test raises it from a spinning thread; a folder read is four short batches, so the
  flag lands between batches by a wide margin rather than by design. It asserts `asked < FOLDER_KEYS`
  rather than an exact number of batches.
- **`text_of` still allocates a `String` per field name** in `folder_fields`. The second clone (the union)
  and the per-cell scan are gone; borrowing the names out of the `redis::Value` would mean changing
  `text_of`, which the rest of the module leans on.
- **An empty or unloaded folder sends nothing** (`open_folder_tab` returns early): untested, as the tree
  only offers the entry for a folder whose keys are loaded and all hashes.
- Unchanged from r1: `total` counts the keys the tree has loaded (an incomplete scan shows the tree's own
  "more keys exist" hint), and a saved folder tab comes back as a plain tab, as a saved key tab does.
- Nothing pushed; five commits on `kanban/Y-43`.

KANBAN-DONE Y-43
