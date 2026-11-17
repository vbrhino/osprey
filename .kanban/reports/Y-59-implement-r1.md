# Y-59 — implement r1

Branch `kanban/Y-59`, commit `8f49709` — "Y-59: name grid and tree rows by their place on screen, not by their data".

## What the leak was

egui 0.37 inserts an entry in `Memory::focus_widgets_cache` (one `Rect`, ~40 B with the `IdMap`
overhead) for every id it has ever seen on a focus-interested widget, and prunes that map only while
the user walks the ui with Tab or the arrows. Anything that handed egui an id naming a *row of data*
grew it for the rest of the session:

- `grid.rs` — `TableBuilder::sense(Sense::click())` (focusable) over cells whose id egui_extras
  derives from `(row_index, col_index)`: one id per cell of the set, ever scrolled past.
- `explorer.rs` — a table/view row's `CollapsingState` under `("columns", database, schema, name)`.
- `key_tree.rs` — `CollapsingHeader::id_salt(("keys", prefix))` per folder.
- `topic_tree.rs`, `index_tree.rs` — nothing: their rows carry auto ids of the ui, which name a
  place and not the data. Tests added to keep it that way.

## Changes

| file | change |
| --- | --- |
| `src/ui/grid.rs` | table senses `Sense::CLICK` (clicks and hover, no focus); the grid's own click targets are `ui.interact` calls on `place.with(("row", slot))` and `place.with(("cell", slot, at))` — `place` is one persistent id (`result grid place`), `slot` is the row slot of the window. The interact comes before the text, so the text stays on top and a hover still reads it. Selection, shift-click, drag-select, double-click, context menu and the pointing-hand cursor are unchanged. |
| `src/ui/explorer.rs` | table/view arrow state under `("columns", slot)`, seeded from the explorer's own `open` set, which stays the truth about what is open. |
| `src/ui/key_tree.rs` | folder row drawn with `CollapsingState::show_header` on `("keys", slot)` seeded from `frame.open`; the row's click toggles `frame.open` (the animated `fully_closed` of a slot is another folder's left behind); a failed folder asks again on the click; its context menu hangs on the header row with `container_context_menu`. |
| `src/ui/topic_tree.rs`, `src/ui/index_tree.rs` | test only. |
| `src/ui/mod.rs` | `focus_ids(&FullOutput) -> Vec<accesskit::NodeId>` (test helper): the ids a frame asked egui for focus with, counted through the accesskit nodes that support `Action::Focus`. |
| `examples/perf_load.rs` | measurement only: `grid_forms_1m_warm`, the grid scenario with the set read through before the count starts (see Left open). |

`Memory::ignore_focus` is not used; egui is not forked or patched.

## Tests

One per list, each scrolling 200 screens of a 10 000-row list (the grid: of a 1 000 000-row set) and
counting the focus ids egui is left holding:

| test | first screen | after 200 screens | bound |
| --- | --- | --- | --- |
| `grid::…scrolling_a_million_rows_asks_egui_for_no_new_focus_ids` | 92 | 94 | `first + 8` |
| `explorer::…scrolling_a_long_object_list…` | 36 | 46 | `first + 16` |
| `key_tree::…scrolling_a_long_key_list…` | 18 | 22 | `first + 16` |
| `topic_tree::…scrolling_a_long_namespace…` | 45 | 51 | `first + 16` |
| `index_tree::…scrolling_a_long_index_list…` | 45 | 51 | `first + 16` |

The delta is a handful of egui's own chrome ids and does not grow with the screens: the same numbers
at 40 and at 200 screens. Before the change the key tree's folder list went 18 → 691 over 40 screens.

The grid's own tests for click, shift-click, drag selection, double-click to the cell view,
right-click menu and Ctrl+C pass unedited.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

clean: fmt no diff, clippy no warnings, `2036 passed; 0 failed; 6 ignored` in the lib suite and every
other suite green.

## Perf — `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load`

before (`155ba0c`, two runs):

```
kib_per_row_drawn=0.47 max_ms=51.49 median_ms=1.27 p95_ms=1.36 rss_before_kib=65184 rss_after_kib=533872 rss_growth_kib=468688
kib_per_row_drawn=0.47 max_ms=53.18 median_ms=1.27 p95_ms=1.36 rss_before_kib=65328 rss_after_kib=534064 rss_growth_kib=468736
```

after:

```
kib_per_row_drawn=0.06 max_ms=3.05 median_ms=1.30 p95_ms=1.37 rss_before_kib=66352 rss_after_kib=122624 rss_growth_kib=56272
```

The curve says it better than the totals: before, RSS climbs with the scroll all the way
(120 MiB at 66 754 rows → 534 MiB at 934 928); after, it flattens once the caches are full
(121 664 KiB at 601 015 rows → 122 128 KiB at 934 928 — 464 KiB over the last 333 000 rows).
The 50–97 ms hitches are gone: `max_ms` is now 3 ms, p95 unchanged at 1.36 ms.

## Acceptance criteria

- perf: p95 1.37 ms ≤ 4 ms, no frame over 16 ms (max 3.05 ms). **RSS growth 56 MiB, over the 32 MiB
  gate** — see Left open 1 for what the rest of it is.
- focus ids bounded after 10 (measured: 200) screens of the million-row grid: 92 → 94.
- grid interaction tests pass unedited.
- 10 000-row trees keep a bounded id count: one test per list, including the two that needed no fix.

## Left open

1. **The stock `grid_forms_1m` number is 56 MiB, not < 32 MiB.** The remainder is not widget state:
   the scroll faults in the pages of the 1 000 000 × 8 store (60 MB of cell text) that the build had
   not made resident. Reading every cell of the set before the count starts — the new
   `PERF_ONLY=grid_forms_1m_warm` — measures the same scroll at
   `rss_growth_kib=6928 max_ms=2.90 p95_ms=1.36`: what a scroll of the grid now holds on to is 6.8 MiB.
   The scenario was left as Y-50 wrote it; the warm variant sits beside it so both readings are one
   command apart. Over the gate or not is the reviewer's call.
2. `app::tests::frame_alloc::a_frame_copies_nothing_of_the_connections_it_holds_open` failed once in
   six full-suite runs with these changes (wide 23 390 vs narrow 23 392; the two are equal when the
   test runs alone, and the baseline passed 8/8). It counts heap blocks from a thread-local counter in
   a shared test binary, so it reads whatever else ran on its thread. Not chased; no source change
   was made to it.
3. The key tree's folder row is drawn with `CollapsingState::show_header` and a truncating label
   instead of `CollapsingHeader`. Same disclosure triangle, same label text and font (the label
   already baked the Body style in); it no longer paints a `collapsing_header_frame` background,
   which the default visuals have off anyway. Worth one look in the app.
4. The explorer still names its database and schema headers by name (`("contents", name)`,
   `("schema", db, schema)`) — bounded by the number of databases and schemas, not by rows scrolled.
   Left as is.
5. The grid's click ids now name a place on screen, so egui's hover/press state follows the place and
   not the row. The selection model itself is data-row based and untouched.

KANBAN-DONE Y-59
