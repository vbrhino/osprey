# Y-41 implement r2 (rework after the r1 reviews)

## Changed

**Test-coverage findings**

1. *criterion 3 had no kittest* — `src/ui/app/tests/key_bodies.rs`
   `a_list_key_counts_its_elements_from_zero_in_weak_text`: opens `shop:cart:7` as a list, ships
   `index`/`value` rows, asserts `BK-001` is painted before `BK-002` (head to tail), that the galleys
   `0`, `1`, `2` are painted in `weak_text_color` and `BK-001` in `text_color` (via the existing
   `colored` helper, the `es.rs` pattern). Mutation-checked: dropping `weak:` in `view.rs` fails it.
2. *criterion 2 was only "the texts exist"* — `a_zset_key_draws_its_ranking_with_a_bar_of_every_score`
   now asserts `Klant 12` is painted before `Klant 48`, that the top bar is `key_view::BAR_WIDTH`
   (the highest score of the page fills the bar) and that the 512 bar is half of it within 5%.
   `BAR_WIDTH` is `pub` for that.
3. *filter paths* — three tests:
   `loading_more_of_a_narrowed_set_keeps_the_glob_and_the_cursor` (`Load more` sends the glob with
   the `Scan` cursor the narrowed page left — mutation-checked by sending an empty filter),
   `emptying_the_member_box_reads_the_whole_key_again` (Cmd+A, Delete, Enter sends `filter == ""`,
   starts over, and the status line stops claiming a filter — mutation-checked),
   `a_pinned_set_offers_no_member_box` (a pinned set keeps its rows on screen and gets no box).
4. *glob escaping* — `a_filtered_page_asks_the_server_to_match_it` now also expects
   `a"b\*` → `MATCH "a\"b\\*"` and `sél*` → `MATCH "sél*"`.
5. `a_list_read_names_the_column_that_is_a_place_not_a_value` kept, now that 1 covers the drawing.
6. *empty scan round* (optional) — `the_next_page_starts_where_this_one_left_off` gained
   `set` / cursor 23 / no entries → `Some(Scan(23))`: a round that matched nothing still has a
   cursor, so the members are further along the scan and not gone.

**Architecture finding 1 — typed text vs applied glob**

- `src/ui/tabs.rs`: `KeyTab.narrowing` is the text in the box; `KeyTab.filter` stays the glob the
  rows on screen were read with.
- `src/ui/app/view.rs` `show_set_filter`: draws the box over `narrowing`, and on the frame Enter
  applies it copies it into `filter` and restarts the read. `read_key` (`panels.rs`) and the status
  line keep using `filter`, so typing without Enter no longer changes what `Load more` asks for or
  what the status claims.

**Taste findings (code-guidelines, architecture 2 and 3)**

- `src/ui/key_view.rs`: `show_filter` returns `bool` (no cloned glob beside the tab's own); the
  ranking header label is the const `RANK`.
- `src/kv/reply.rs`: `page_command` uses `if filter.is_empty()` and `quote_arg` (one call, no
  shadowed binding); `list_set` picks `(spec, first)` in one branch, with the new `NUMBER_VALUE`
  const for the non-window arrays.
- Architecture 3 (`page_command` can also put `MATCH` on `HSCAN` though only a set has a box):
  left as it is — the scan kinds are one family, the capability is tested, and no branch of the
  card's UI depends on it.

## Verification

- `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — pass
  (1898 lib tests, 11 test targets, 0 failures).
- `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored --test-threads=1` — 43 passed.
- `… cargo test --test uat -- --ignored --test-threads=1 redis` — 3 passed.
- Release-only sort perf test not run (debug build).

## Open

1. `ZRANGE … REV WITHSCORES` still deviates from the architecture line `ZRANGE k 0 999 WITHSCORES`;
   the card's "highest first" needs `REV`, and paging keeps the top of the ranking on page one.
   The architecture text needs the `REV`.
2. Set filter still sits in the body above the members, not in the tree's filter box (the tree box
   re-roots the tree and matches key names). Server-side `SSCAN … MATCH` is what the acceptance
   criterion asks for and is covered live; placement stays the owner's call.
3. `index` counts from 0 (the place Redis gives an element); the grid's own gutter still counts
   display rows from 1.
4. `src/ui/grid.rs` (`GridView.weak`) is still outside the card's file list — it is how "index weak"
   is drawn.
5. Pre-existing UAT failures, unchanged by this card: `sql::browsing_a_table_shows_its_first_thousand_rows`,
   `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first` (`No nodes found
   matching the query: demo_shop`); they fail the same way on the branch's base `01f03bb`.
6. `key_view::BAR_WIDTH` is now `pub` so a test can name a full bar.

## Commits

`8d23c00`, `940d788` on `kanban/Y-41` (not pushed).

KANBAN-DONE Y-41
