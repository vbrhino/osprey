# Y-41 implement r1

## Changed

- `src/kv/reply.rs`: `page_command(key, kind, from, filter)` builds a paged key read and lets a scan
  ask the server to `MATCH` a glob (`view_command` = `page_command` with an empty filter); `SSCAN`
  and `HSCAN` carry ` MATCH …`; a zset page reads `ZRANGE k a b REV WITHSCORES` (highest score
  first, window indices counted from that end); an `LRANGE` window shapes as `index|int`, `value`
  and numbers from its own start counted from 0 — other arrays keep `#` from 1.
  Tests: `a_filtered_page_asks_the_server_to_match_it`, `a_list_page_numbers_from_its_own_start`,
  `each_type_draws_its_own_body…` untouched; `a_key_named_withscores_keeps_a_list_a_list` and
  `other_arrays_and_sets_are_numbered_from_one` retargeted so the `#` rule is still caught.
- `src/kv/protocol.rs`: `KvCommand::ReadKey` carries `filter: String` (a Redis `MATCH` glob, empty
  = every entry).
- `src/kv/worker.rs`: `read_key`/`read_page` pass the filter into `page_command`.
- `src/ui/tabs.rs`: `KeyTab.filter` — what the body asks the server for.
- `src/ui/app/panels.rs`: `read_key` sends the tab's filter and shows it in the console strip.
- `src/ui/key_view.rs` (new): `Body::{Value, Ranking, Grid}` chosen per type; `show_value` (string:
  value view fills the body, Copy, `no value`); `show_ranking` (`# | member | score` + bar of the
  score against the highest score on the page, click picks the cell for the value pane);
  `show_filter` (Enter applies the member glob); `weak_column` (the `index` of a list read).
  Tests: `each_type_draws_its_own_body_and_an_unshaped_read_draws_the_grid`,
  `the_score_bar_is_the_share_of_the_highest_score_on_the_page`,
  `a_member_keeps_its_place_in_the_ranking_when_rows_are_hidden`,
  `the_body_of_a_string_is_its_value_and_no_grid_header`, `a_string_without_a_value_says_so`,
  `the_member_box_narrows_on_enter_only`, `a_list_read_names_the_column_that_is_a_place_not_a_value`.
- `src/ui/grid.rs` (outside the card's file list, see Open): `GridView.weak: Option<usize>` — that
  column's text is drawn in the weak colour, as the row gutter already is.
- `src/ui/app/view.rs`: `show_slot` picks the body (string → value body, zset → ranking, else grid);
  `show_set_filter` draws the member box above the live set only and restarts the read on apply;
  `key_status` says `12 of 5 000 matching sess-a*` while a filter stands.
- `src/ui/app/tests/key_bodies.rs` (new): `a_string_key_shows_its_value_with_no_grid_and_no_pane`,
  `a_zset_key_draws_its_ranking_with_a_bar_of_every_score`,
  `narrowing_a_set_asks_the_server_for_the_matching_members`,
  `a_key_that_is_not_a_set_offers_no_member_box`.
- `tests/live_redis.rs`: `read_filtered(…)`; `a_filtered_set_reads_only_the_members_the_server_matches`
  (5 000 members, `sess-a*`, 500 matches spread over the whole set — a local filter over the first
  page misses the ones a later scan round brings); the paged-list test now expects `index` 0..2499.
- `tests/uat/redis.rs`: `a_key_opens_in_the_shape_of_its_type` — `shop:config:feature:dark` shows `on`
  with no `value` header, `shop:leaderboard` starts at `Klant 12` and holds `980`/`512`/`Klant 48`,
  `shop:cart:7` shows `0`/`1`/`2` and `BK-001` first. Screenshots in
  `target/uat/a_key_opens_in_the_shape_of_its_type/`.

## Verification

- `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — pass
  (1894 lib tests, 11 test targets, 0 failures).
- `REDIS_TEST_* cargo test --test live_redis -- --ignored --test-threads=1` — 43 passed.
- `REDIS_TEST_* cargo test --test uat -- --ignored --test-threads=1 redis` — 3 passed.
- Fixtures re-seeded first: `cargo run --example seed_fixtures` (Redis 54 `shop:*` keys; SQL
  `demo_shop` re-seeded while checking the pre-existing UAT failures below).
- Release-only sort perf test not run (debug build).

## Open — for the review seats

1. **`REV` deviates from the architecture line.** `.kanban/architecture.md` "Middle panel" says
   `ZRANGE k 0 999 WITHSCORES`. The card's acceptance ("`Klant 12` first with score 980") is the top
   of the ranking, and `ZRANGE … WITHSCORES` answers lowest-first — the top would sit on the last
   page. The read is now `ZRANGE k 0 999 REV WITHSCORES`; the architecture line needs `REV`.
2. **Set filter placement.** The card says "the tree filter box narrowing it". The box was built in
   the body above the members (`key_view::show_filter`, hint `narrow the members`): the tree's box
   re-roots the tree on Enter and matches key names, not members — one box doing both would move the
   tree while narrowing a set. Behaviour asked by the acceptance criterion (server-side
   `SSCAN … MATCH`) is in and covered live; placement is the owner's call.
3. **`index` counted from 0** (the place Redis gives an element), not 1 as the old `#` gutter did.
   The grid's own row gutter still counts display rows from 1. Live expectation updated.
4. **`src/ui/grid.rs` touched** although the card lists `reply.rs`, `app/view.rs`, `key_view.rs`,
   `tests/live_redis.rs`: "index weak" needs a per-column drawing flag; `GridView` is that flag.
5. **Pre-existing UAT failures, not from this card**: `sql::browsing_a_table_shows_its_first_thousand_rows`,
   `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first` fail with
   `No nodes found matching the query: By { label: "demo_shop" }` — they fail the same way on the
   branch's base commit `01f03bb` (checked by checking that commit out and running one of them).
   The other 11 UAT scenarios pass.

## Commits

`c6c05f9`, `2566fc3`, `feedf53`, `a0df719`, `3a44ebc` on `kanban/Y-41` (not pushed).

KANBAN-DONE Y-41
