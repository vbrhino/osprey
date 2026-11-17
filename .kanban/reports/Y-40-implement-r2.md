# Y-40 — implement r2

Round 1 (commits `f1ac49b`…`caf7d94`, report `.kanban-out/Y-40-implement-r1.md`) landed `ui::value_view`,
the value pane and the grid display. No review reports for Y-40 exist in `.kanban/reports/`, so r2 is a
self-review pass over that work: re-read the card against the code, and fix what it turned up.

## Changed in r2

| file | change |
| --- | --- |
| `src/ui/app/view.rs` | `show_value_body` reads the picked cell through `source_row(order_of(…), cell.row)` instead of `set.cell(cell.row, cell.col)`. The grid's selection is a **display** row; a header click on a key tab runs `sort_local` (`apply_grid_action` falls through to it for every tab that is not a table or index tab), so from the first sort on the pane showed the value of another row — and its `Copy` put that other value on the clipboard. This is the same mapping the bottom cell viewer already does. |
| `src/ui/app/tests/value_pane.rs` | `the_pane_reads_the_row_behind_the_order_the_grid_draws_in`: sorts the `shop:customer:1` hash by `field`, picks the value cell of the first drawn row, and requires the pane to say `text · 9 B` (the city) and not `text · 7 B` (the name above it in the set). |

Verified the new test bites: with the `source_row` mapping removed it fails with the pane showing
`text · 7 B` / `Klant 1` while the grid draws `Antwerpen` in that row.

Nothing else in the r1 code needed changing: the cache salt, the size cap, the array cap, the epoch
ranges, the fold persistence and the width persistence all hold against the card and the architecture
section "Middle panel".

## Files on the branch now

`src/ui/value_view.rs` (new), `src/ui/grid.rs`, `src/ui/app/view.rs`, `src/ui/app.rs`,
`src/ui/mod.rs`, `src/store/settings.rs`, `src/ui/app/tests/value_pane.rs` (new),
`src/ui/app/tests/mod.rs`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

clean — 1858 passed / 0 failed in the lib (15 new tests), 11 `test result: ok` lines across all suites,
0 failures.

Live suites, prefix from the working rules (`--ignored --test-threads=1`):

```
--test live_redis    42 passed
--test live         108 passed
--test live_es       19 passed
--test uat           10 passed, 3 failed
```

The three `uat` failures (`sql::browsing_a_table_shows_its_first_thousand_rows`,
`sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`) are pre-existing: they fail
the same way on `b673ffa` with the whole of `src/` reverted to before Y-40 — they wait for a `demo_shop`
database the test server does not have. Not touched.

## Commits

```
dd5981e Y-40: the value pane reads the row behind the order the grid draws in
```

## Left open

- **A binary Redis field never reaches the hex dump.** `src/kv/reply.rs::write_bytes` turns non-UTF-8
  bytes into escaped text (`\x00\xff\x10`) before they enter the arena, so `value_view` sees ASCII and
  classifies the cell as `text`. The hex path in `value_view` is complete and tested on bytes, but a key
  tab cannot reach it until the KV read path ships raw bytes (or a marker) into the arena. `src/kv/` is
  outside this card's boundaries, so it is left for the owner: either widen the read path, or accept
  `\xHH` text for binary and drop the hex promise for Redis.
- **Two places show the picked cell on a key tab.** The bottom cell viewer
  (`app::export.rs::show_cell_viewer`) and the new pane draw the same cell at once. The card asks for the
  pane and says nothing about the viewer; removing it for key tabs is an owner decision.
- **Objects are not item-capped.** The card caps arrays at 1 000 items; an object with 10 000 keys lays
  out 10 000 rows. Same fix as the array cap if wanted.
- **The grid's one-line JSON parses the cell.** `compact_json` runs only on a visible cell whose text
  holds a newline and starts with `{`/`[`; plain cells are untouched. Within the performance rule's
  "display transform of visible cells".
- The pane is drawn for key tabs only (`key_tab()`); ES (Y-45) and Pulsar (Y-35) take it in their own
  cards. `value_view` itself takes bytes and is engine-agnostic.

KANBAN-DONE Y-40
