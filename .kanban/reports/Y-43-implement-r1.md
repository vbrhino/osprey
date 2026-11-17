# Y-43 — A Redis folder of hashes as one table — implement r1

Branch `kanban/Y-43`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-43`.
Commits on top of `876c094`:

| commit | step |
| --- | --- |
| `8167344` | the worker reads a folder of hashes as one table |
| `58e6748` | a folder of hashes opens as one table from its menu |
| `e174b78` | live tests for the folder table read |
| `9c36605` | one command-name helper for the Redis app tests |

## What changed

### The read — `src/kv/*`

| file | change |
| --- | --- |
| `src/kv/protocol.rs` | `KvCommand::FolderTable { query_id, keys }`: the folder read, asked under a query id so its events land in the tab that asked. |
| `src/kv/reply.rs` | limits and names: `FOLDER_KEYS` 200, `FOLDER_FIELDS` 100, `FOLDER_BATCH` 50, `KEY_COLUMN` `key`, `FOLDER_CUT` `…`. `folder_read_command(key)` → `HSCAN <key> 0 COUNT 100` (key quoted the way the rest of the protocol quotes). `folder_table(keys, replies)` builds the one `ResultSet`: a row per key, `key` first, then every field name in the order it first appears; a hash whose scan says more fields follow, or that answered more than 100, gets the `…` column and cell. A key that answered nothing (gone, or no longer a hash) keeps its row with empty cells. |
| `src/kv/worker.rs` | `FolderTable` is a query command (cancellable, answered under its own id, fails the tab and not the worker). `read_folder` caps the keys at `FOLDER_KEYS`, sends them in batches of `FOLDER_BATCH` as one `redis::Pipeline` per batch (`ignore_errors`, so an error reply stays in its key's slot), checks the cancel flag before every pipeline, and ships `ResultStarted` / `Rows` / `QueryDone` for one set. `folder_pipeline` builds the batch; `end_folder` answers a failure under the query that asked. |

### The folder — `src/ui/key_tree.rs`

- `KeyTreeAction::OpenTable(String)`.
- `KeyTree::folder_keys(prefix)`: the loaded keys under a prefix, sorted.
- The folder header's context menu offers `Open as table` (icon `icons::TABLE`) only when the tree has keys loaded under that prefix and every one of them is a `hash`.
- Row heights untouched: the entry hangs on the existing header response.

### The tab — `src/ui/tabs.rs`

- `TabSource::Folder(FolderTab { prefix, keys, total })`, `Tab::folder_tab()`, `Tabs::open_folder(profile_id, prefix, keys, total)` — one tab per connection and folder, reused when it is already open, named for the folder (`shop:customer`), console folded.
- Its console line is a comment the app wrote: `# 200 of 450 hashes of shop:customer`. Editing it frees the console, as for a key tab.

### The app — `src/ui/app/*`

| file | change |
| --- | --- |
| `connection.rs` | `TreeAsk::Keys(KeyTreeAction::OpenTable(prefix))` → `open_folder_tab`. |
| `panels.rs` | `open_folder_tab`: keys from what the tree already listed (nothing is read before the menu is used), capped at `FOLDER_KEYS`, tab opened, read sent. `read_folder`: starts the query in the tab, clears results, sends `FolderTable`. |
| `view.rs` | status line `200 of 450 keys`; the grid's `open` column is the `key` column of a folder set; `GridAction::Open` → `open_row_key` opens that key's own tab; filter matches extended for the new source. |
| `refresh.rs` | the refresh menu does not apply to a folder tab: it has no command to run again. |

### The grid — `src/ui/grid.rs`

- `GridView::open: Option<usize>` and `GridAction::Open { row }`: clicking a cell of that column selects the cell as any other cell does and asks for its row; the cell gets the pointing-hand cursor. A click that ends a selected block asks for nothing extra.

## Tests

13 new tests, each with the one-line comment above it:

| where | test |
| --- | --- |
| `src/kv/reply.rs` | a folder of hashes lands one row per key with every field in its column · a hash with more fields than the table holds shows the first hundred and a mark · a folder table keeps a key that answered nothing · a folder read asks one hash for its first page of fields |
| `src/kv/worker.rs` | a folder read without a connection answers its own query · one batch of a folder table goes out as one pipeline of bounded hash reads (50 commands in one packed request, each `COUNT 100`, no `HGETALL`) |
| `src/ui/key_tree.rs` | a folder of hashes offers the table and a folder with a string in it does not |
| `src/ui/grid.rs` | clicking a cell of the open column asks for its row (and a cell of another column asks for nothing) |
| `src/ui/app/tests/folder_tabs.rs` | `Open as table` reads the folder keys in key order under a tab of its own · a folder larger than the table is read to its limit and says so · clicking a row's key in the folder table opens that key |
| `tests/live_redis.rs` | `a_folder_of_hashes_opens_as_one_table` — fixture `shop:customer`: columns `key name city`, one set, 50 rows in key order, `shop:customer:1` = `Klant 1` / `Antwerpen` · `a_folder_of_four_hundred_and_fifty_hashes_is_read_as_two_hundred_bounded_scans` — 450 seeded hashes: the table holds 200 rows and the connection carried exactly 200 `HSCAN`s and nothing else besides the login handshake |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt --check`: clean.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: 1948 passed / 0 failed / 6 ignored (lib), plus 3, 4, 2, 7, 16 passed in the other suites; the live suites are `#[ignore]`d there. The release-only sort perf test is one of the ignored ones in a debug build — not touched.

Live servers (`mssql-ui-test` 14330, `mssql-ui-redis` 16379, `mssql-ui-es` 19200, `mssql-ui-pulsar` 16650), fixtures re-seeded with `cargo run --example seed_fixtures`:

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live_redis -- --ignored --test-threads=1
```
→ 48 passed, 0 failed (46 before this card + the 2 new ones).

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live -- --ignored --test-threads=1
```
→ 108 passed, 0 failed (the card changes shared UI and `Event` handling, so the SQL suite was run as well).

UAT, all four engines in the environment: 14 passed, 0 failed, 4 filtered out (Pulsar env not named as the suite expects — pre-existing, unrelated).

## Left open

- **"in 4 pipelines"**: the live test counts the 200 `HSCAN` commands and asserts nothing else went out; the batching into one request per 50 keys is asserted at the worker (`one_batch_of_a_folder_table_goes_out_as_one_pipeline_of_bounded_hash_reads`). The recording proxy cannot see pipeline boundaries on the wire without becoming flaky, so the round-trip count is not asserted live.
- **`total` is what the tree loaded.** If the folder's scan was incomplete, the status reads `200 of 200 keys` while the folder holds more; the tree's own `more keys exist — narrow the prefix` hint is the only signal. Same for `Open as table` being offered: it judges the loaded keys, so a string further down an unscanned folder can still sit under the entry — that key then keeps its row with empty cells (its error reply stays in its slot).
- **A folder tab is not restored as a folder tab.** Saved tabs store title/console/profile, like key tabs do; a restored folder tab is a plain tab holding the comment line. Unchanged behaviour for key tabs, so left as is.
- **No column filters on a folder table** (`TabSource::Folder` carries no filters), as for key tabs; copy/export work as for any set.
- Nothing was pushed; four commits sit on `kanban/Y-43`.

KANBAN-DONE Y-43
