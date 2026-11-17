# Y-41 — Each Redis type gets its own body

You implement card Y-41 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-41-*.md`. Nothing else on the
board concerns you.

## Goal
The per-type bodies of R:A.

- Live Redis: `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!'`
  (`tests/live_redis.rs`, `--ignored`). Fixture keys `shop:*` from `examples/seed_fixtures.rs`.

## Boundaries
`src/kv/reply.rs`, `src/ui/app/view.rs`, a new `src/ui/key_view.rs`, `tests/live_redis.rs`, tests.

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# Y-41 review r1 — test-coverage

`cargo test -q` passes. fmt and clippy not run.

## Findings

1. src/ui/app/tests/key_bodies.rs (whole file) — acceptance criterion 3 (`shop:cart:7`: indexes 0..2 weak, `BK-001` first) has no kittest. The file has string, zset, set and hash tests but no list test. The `index` weak colour and the head-to-tail order are checked only by `weak_column` (names the column) and `reply.rs` shaping (the 0-based numbers); the `uat/redis.rs` run is `#[ignore]` and checks no colour. Nothing asserts that the grid draws the index weak, so a bug in `weak:` or `draw_cell_text` (src/ui/grid.rs:625-640, 774-784) passes every test. Add an app-level test that opens a list with `index`/`value` columns, with `BK-001` the first value cell. It should assert the `0`, `1`, `2` galleys use `weak_text_color` and the value cells use `text_color`. `es.rs:404-420` is the pattern.

2. src/ui/app/tests/key_bodies.rs:206 — criterion 2 says `Klant 12` is first with score 980 and a full bar, `Klant 48` 512 and about half. The test:
   - checks only that the texts exist, so a reversed row order would still pass;
   - checks that bar 0 is more than 1.7× bar 1, but not that bar 0 is full (`BAR_WIDTH`);
   - never asserts that `Klant 12` is painted before `Klant 48`.

   Add the order assertion and a full-bar width assertion. The `REV` command is unit-tested only as a string (reply.rs `view_command`), so the on-screen order claim has no test at all.

3. src/ui/app/tests/key_bodies.rs:257 — the narrowing test covers only the first Enter. Missing paths in the new flow (panels.rs:298-322, view.rs show_set_filter):
   - (a) Enter on an emptied box must send `filter == ""` and restore the unfiltered status line. A bug that ignores the empty glob passes.
   - (b) `Load more` while a filter is set must carry `tab.filter` with the cursor. This is the 5 000-member case: if it dropped the filter, page 2 would be unfiltered.
   - (c) A pinned set (`slot != Set(0)`) gets no box.

   (b) is the likeliest real regression. Add a test sending `read_key(.., true)` after a filter is applied and asserting the `ReadKey` carries the glob and the `Scan` cursor.

4. src/kv/reply.rs `a_filtered_page_asks_the_server_to_match_it` — the glob passes through `escape_bytes`. No case has a quote, backslash or non-ASCII byte in the pattern. A pattern like `a"b` or `\*` would be mis-escaped without failing anything. Add one such case, with the expected quoted form from `quote_escaped(&escape_bytes(..))`.

5. src/ui/key_view.rs:361 `a_list_read_names_the_column_that_is_a_place_not_a_value` — it tests only the name lookup. It is a pure helper, so it is not exempt, but alone it catches little. Finding 1's test covers the real behaviour. This test is fine to keep once that exists.

6. tests/live_redis.rs `a_filtered_set_reads_only_the_members_the_server_matches` — good, and the criterion-4 `#[ignore]` live test does exist. It does not assert that the command was `SSCAN … MATCH`; it checks only the observable result, which is fine. One gap: the test never applies a filter that matches nothing on a page, which is the case where SSCAN returns an empty page with a non-zero cursor. The test loop does tolerate it, but nothing asserts that `next` survives an empty page in the worker. Optional.

## Verdict

Findings 1, 2 and 3 are missing tests for stated criteria or for the filter-on-next-page path.




