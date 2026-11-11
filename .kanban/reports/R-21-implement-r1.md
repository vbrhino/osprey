# R-21 — implement report (round 1)

## Changed

`src/ui/key_tree.rs` (only file touched; +228 / -14).

| Change | What it does |
|---|---|
| `KeyTree.listed: HashMap<String, Vec<KeyNode>>` | children per listed prefix. Cut when a scan answer is stored (`store` clears it) or the tree is reset; `show_level` takes the list out of the map for its level and hands it back after drawing, so the recursion can keep the map while it draws. A frame that lists a prefix again does no `children(..)` call. |
| `KeyTree.open: HashSet<String>` | the folders last drawn open (`CollapsingResponse::fully_closed`). A closed folder is one row a frame can count; an open one is drawn. |
| `show()` → `ScrollArea::show_viewport` | the viewport rect gives the band of rows the frame shows (`content y` → `ui y` by adding `ui.max_rect().top()`); it is carried in `Frame.visible`. |
| `show_children(..)` | lays out only the rows inside that band. Rows outside it (keys, and closed folders whose open state is known) are counted at the height of the rows the frame drew — measured from the first key row (`Frame.row`) and the first folder header (`Frame.header`) — and their space is kept with one `allocate_space`. An open folder is always drawn; its children are virtualized inside it. |
| key label `.truncate()` | one line per key: the height a skipped row is counted at only holds while every key row has that height. |
| `show_node(..)` takes `&KeyNode` | the level keeps its cached `Vec` instead of cloning every row to hand it over. |

Public interface unchanged: `KeyNode`, `children(..)`, `KeyTree::{new,reset,request,apply,show}`, `KeyTreeAction` — as fixed in `.kanban/architecture.md`. No new public items, no new dependencies, no `unwrap`/`expect` outside tests, no `#[allow(..)]`.

New tests (both verified to fail under the mutation they guard):

- `a_new_scan_answer_for_a_prefix_replaces_its_cached_children` — fails when `store` stops clearing `listed` (the tree keeps listing the previous answer's keys).
- `scrolling_down_a_long_list_of_keys_reaches_its_last_row` and `scrolling_down_a_long_list_of_folders_reaches_its_last_one` — fail when skipped rows stop keeping their space (the tail of a long list never comes on screen). The folder one also asserts the folders out of view are not drawn.

All 14 existing key tree tests pass unchanged.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `889 passed; 0 failed; 5 ignored` in the lib, plus 2 / 6 / 10 in the integration targets (live tests ignored).

## Performance — `PERF_ONLY=key_tree_10k cargo run --release --example perf_frames`

before (this machine, HEAD `aadcd47`):

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
key_tree_10k         10000   30       17.7       20.2       20.7        4.0  OVER
```

after:

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
key_tree_10k         10000   30        0.1        0.1        0.1        4.0  ok     (p95 0.08)
key_tree_10k         10000   60        0.1        0.2        0.2        4.0  ok     (p95 0.15)
```

p95 20.2 ms → 0.15 ms, budget 4.0 ms. The card's baseline of 19.6 ms matches this machine's 20.2 ms within noise.

Step measurement, worth knowing for the next perf card: caching the children alone did **not** help (p95 22.0 ms — the frame cost is laying out 10 000 rows, not cutting them); the row windowing is what brought it down.

Other scenarios untouched: `grid_wide_scroll` 13.0 (over 8.0), `grid_big_cells` 20.0 (over 16.0), `explorer_10k` 19.0 (over 4.0) — other cards.

## Left open

- Key names are now cut to one line instead of wrapping. Needed for uniform row heights; a wrapped key row would be counted at the wrong height when it is out of view.
- An **open** folder is always laid out: the height of its subtree is unknown before it is drawn, and egui keeps the open state of `CollapsingHeader`. Its own children are virtualized, so the cost is one header per open folder, not its whole subtree.
- A folder that has never been drawn is counted as closed (egui's default) — correct, but it means the first frame of a level draws one row per row kind to measure the heights.
- `explorer_10k` (19.0 ms) has the same shape of problem in `src/ui/explorer.rs`; out of scope here.

Commits on this branch: `d692c65` (cache + windowing), `86519e0` (folder rows, tests, docs). Not pushed.

KANBAN-DONE R-21
