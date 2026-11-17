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

VERDICT: rework

KANBAN-DONE Y-41
