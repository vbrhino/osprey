# R-22 — implement report (round 1)

Branch `R-22`, commits `2f76c33` (implementation) and `44e0919` (test wording).

## Changed files

- `src/ui/explorer.rs` (only file touched, +185 / −88)

## What changed

1. **No per-frame map churn, no per-frame node clones** (`show_children`, `src/ui/explorer.rs:209-250`)
   - `show_children(&mut self, ui, node: &Node, frame)` — takes the node by reference; callers build
     the node once per branch and pass `&node` (previously every frame cloned the node into
     `remove` + `insert`).
   - the map entry stays in place: the `Vec<Item>` is taken out of its `Loaded::Ready` slot with
     `std::mem::take` while the rows are drawn (a row can open a node of its own) and put back into
     the same slot afterwards. `remove`/`insert` per frame are gone.
   - `retry_toggled` takes `&Node` instead of a `FnOnce() -> Node` closure; the node it was given is
     already built for the lookup.
   - Node construction per frame is now bounded by the viewport: 1 (Databases) + databases +
     schemas×4 + visible object rows, instead of one per object.
2. **Only visible rows are laid out** (`show_children_rows`, `show_rows`, `tree_row_height`)
   - `show_rows(ui, row_height, total, draw)` draws `total` rows of equal height inside the tree's
     one scroll area: rows above the viewport are reserved as space, the rows the viewport shows are
     laid out, the rows below it are reserved as space. It is the equivalent the brief allows — a
     nested `ScrollArea::show_rows` would have given every branch its own scrollbar and taken the
     object list out of the tree's scroll area.
   - applied to the lists that can hold thousands of rows: the objects of a schema (filtered first,
     so the window is over the rows the filter lets through), the columns of an object, and the
     starred tables of a database. Databases and schemas are still drawn in full — they are bounded
     by the server and their rows expand.
3. **Test** `a_long_object_list_scrolls_to_its_last_row`: 1 000 tables under one branch, scroll to
   the end, the last row must be on screen. It fails when the skipped rows are not reserved as
   space (checked by mutation: without the two `add_space` calls the test fails).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings, `896 passed; 0 failed; 5 ignored` (unit) plus 2 + 6 + 10 integration
tests, all existing explorer tests unchanged and passing.

## perf_frames — `PERF_ONLY=explorer_10k cargo run --release --example perf_frames`

before (measured on this branch before the change; the card's baseline was p95 20,5 ms, this
machine measured higher under load):

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30       27.3       30.4       31.0        4.0  OVER
```

after (three runs):

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30        0.2        0.2        0.2        4.0  ok
explorer_10k         10000   30        0.2        0.2        0.2        4.0  ok
explorer_10k         10000   30        0.1        0.1        0.2        4.0  ok
```

p95 0,16–0,19 ms against a 4 ms budget. The other scenarios are untouched by this card and still
over budget: `grid_wide_scroll` p95 13,7 ms (budget 8,0), `grid_big_cells` p95 21,4 ms (budget 16,0),
`key_tree_10k` p95 0,09 ms (ok).

## Left open / for the reviewers

- `show_rows` assumes rows have equal height. A table whose columns are open is taller than one row,
  so scrolling past an expanded table moves the rows below it up by what it grew, and the scroll bar
  is a little short. This is the same assumption egui's own `ScrollArea::show_rows` makes; it is
  named in the doc comment of `show_rows`. Making it exact needs the open rows of a branch tracked
  in the explorer (their column counts are already in the cache) — not done here.
- "only the visible rows are laid out" is not observable from a unit test: egui culls text outside
  the clip rect out of `output.shapes`, so an assertion on painted text passes with or without
  windowing (verified by mutation). The windowing itself is carried by the perf number; the test
  carries the space reservation.
- Filtering a long branch builds a `Vec<&Item>` of the matching rows each frame (one allocation per
  open branch, only while a filter is set).

KANBAN-DONE R-22
