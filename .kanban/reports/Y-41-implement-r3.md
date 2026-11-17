# Y-41 implement r3

## The findings in the brief

The brief's "Rework round 3" section pastes the **r1** test-coverage review. Its findings landed in
round 2 (`8d23c00`, `940d788`); re-checked against this branch, each is covered:

| finding | where it is covered now |
| --- | --- |
| 1 — no kittest for criterion 3 (list `0..2` weak, `BK-001` first) | `src/ui/app/tests/key_bodies.rs::a_list_key_counts_its_elements_from_zero_in_weak_text` — `BK-001` painted before `BK-002`, galleys `0`/`1`/`2` in `weak_text_color`, `BK-001` in `text_color` |
| 2 — ranking order and bar sizes unasserted | `a_zset_key_draws_its_ranking_with_a_bar_of_every_score` — `Klant 12` painted before `Klant 48`, top bar = `key_view::BAR_WIDTH`, 512 bar half of it within 5% |
| 3a — emptied box must send `filter == ""` | `emptying_the_member_box_reads_the_whole_key_again` |
| 3b — `Load more` must carry the glob with the cursor | `loading_more_of_a_narrowed_set_keeps_the_glob_and_the_cursor` |
| 3c — a pinned set gets no box | `a_pinned_set_offers_no_member_box` |
| 4 — glob escaping (`"`, `\`, non-ASCII) | `src/kv/reply.rs::a_filtered_page_asks_the_server_to_match_it` — `a"b\*` → `MATCH "a\"b\\*"`, `sél*` → `MATCH "sél*"` |
| 5 — the name-lookup helper alone catches little | kept, now beside the drawing test of finding 1 |
| 6 (optional) — `next` survives an empty scan page | `the_next_page_starts_where_this_one_left_off` gained `set` / cursor 23 / 0 entries → `Some(Scan(23))` |

## Changed in this round

The r1 review also said the on-screen ranking order had *no test at all* — the `REV` read was only
asserted as a string. Two tests close that:

- `tests/live_redis.rs::a_big_zset_pages_its_windows_with_each_score_by_its_member` — the first page
  of a 2 500-member zset starts at `m2499` with score `2499`: the read really asks the server for
  the top of the ranking, not only in the command string.
- `src/ui/app/tests/key_bodies.rs::a_picked_member_of_the_ranking_shows_its_own_value` — with the row
  filter keeping one member, clicking that member's cell puts *that* member in the value pane: the
  ranking draws display rows through the order, and the pane reads the row of the set behind them.
  Mutation-checked: returning the source row instead of the display row from `show_ranking` fails it.

Files: `tests/live_redis.rs`, `src/ui/app/tests/key_bodies.rs`.

## Verification

- `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — pass
  (1899 lib tests, 11 test targets, 0 failures).
- `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored --test-threads=1` — 43 passed.
- `… cargo test --test uat -- --ignored --test-threads=1 redis` — 3 passed.
- Release-only sort perf test not run (debug build).

## Acceptance criteria — where each is proven

| card criterion | test |
| --- | --- |
| `shop:config:feature:dark` shows `on` as a value, no grid header | `a_string_key_shows_its_value_with_no_grid_and_no_pane`; UAT `a_key_opens_in_the_shape_of_its_type` (fixture key) |
| `shop:leaderboard` — `Klant 12` first, 980 full bar, `Klant 48` 512 half bar | `a_zset_key_draws_its_ranking_with_a_bar_of_every_score`; live zset paging starts at the highest score; UAT scenario for the fixture key |
| `shop:cart:7` — indexes 0..2 weak, `BK-001` first | `a_list_key_counts_its_elements_from_zero_in_weak_text`; `a_list_page_numbers_from_its_own_start`; UAT scenario |
| live: 5 000 members, `sess-a*`, only matching members via `SSCAN … MATCH` | `a_filtered_set_reads_only_the_members_the_server_matches` |

## Open (unchanged, for the review seats and the owner)

1. `ZRANGE … REV WITHSCORES` deviates from the architecture line `ZRANGE k 0 999 WITHSCORES`
   (`.kanban/architecture.md`, "Middle panel"). The card's "highest first" needs `REV`; the design
   line needs the word. Not edited here — the architecture file is outside the card's boundaries and
   the r1 architecture review said no change was needed.
2. The member filter box sits in the body above the members, not in the key tree's filter box as the
   card words it: the tree box re-roots the tree and matches key names, one box doing both would move
   the tree while narrowing a set. The behaviour the acceptance criterion asks for (server-side
   `SSCAN … MATCH`) is in and covered live. Placement is the owner's call.
3. `index` counts from 0 — the place Redis gives an element; the grid's own gutter still counts
   display rows from 1.
4. `src/ui/grid.rs` (`GridView.weak`) is outside the card's file list; it is how "index weak" is drawn.
5. Pre-existing UAT failures, unrelated to this card: `sql::browsing_a_table_shows_its_first_thousand_rows`,
   `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first` (`No nodes found
   matching the query: demo_shop`); they fail the same way on the branch's base `01f03bb`.

## Commits

`3091b0c` on `kanban/Y-41` (not pushed); round 2: `8d23c00`, `940d788`; round 1: `c6c05f9`…`3a44ebc`.

KANBAN-DONE Y-41
