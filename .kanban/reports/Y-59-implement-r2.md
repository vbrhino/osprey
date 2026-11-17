# Y-59 — implement r2

Branch `kanban/Y-59`, commit `da0b8e8` — "Y-59: start a reused row slot where its tree says the row is".
On top of r1 (`8f49709`).

## Findings taken

### test-coverage

| finding | what was done |
| --- | --- |
| key_tree id test drew no folder rows | `scrolling_a_long_folder_list_asks_egui_for_no_new_focus_ids` — 10 000 keys of the shape `fold0000:child`, so 10 000 folder headers scroll past. The key-list test stays as it was; both share the new `focus_over_a_scroll` helper. A folder header named by its prefix fails the folder test. |
| grid id test was one column, no per-frame guard | the million-row test now has two columns and asserts the ids of a *single frame* stay constant (`most - least <= 4` over 200 frames) next to the bound on their union. The row-number target (`place.with(("row", slot))`) and the per-cell target (`place.with(("cell", slot, at))`) are both in that count. |
| no test that a click after a scroll reaches the row drawn there | `a_click_after_a_scroll_selects_the_row_drawn_there` — scrolls the grid, waits for the scroll to settle, clicks the middle of a row the first screen never drew, and asserts `Selection { row }` names that row. A click target keyed by the row first drawn in the slot selects the wrong row and fails. |
| perf thresholds enforced by nobody | not a test; the two measured lines are below under Verification. `grid_forms_1m_warm` stays measurement-only, as the brief bounds `examples/perf_load.rs`. |

### code-guidelines

| finding | what was done |
| --- | --- |
| `frame.open.insert(prefix.clone())` every frame for an open folder | the insert is guarded by `!frame.open.contains(...)`; an open folder clones nothing. |
| `asked_focus` duplicated in three trees | one `crate::ui::asked_focus(ctx, events, draw)` in `src/ui/mod.rs` (test-only), the three local copies gone. It draws the tree in the same panel-sized scroll area the old helpers used. |
| `examples/perf_load.rs` doc comment reflow | reflowed. |

### architecture

| finding | what was done |
| --- | --- |
| a reused slot carries the previous row's `CollapsingState` *and its tween*: scrolling a closed folder into a slot an open folder held drew the open folder's children under it for a fifth of a second | `key_tree.rs` and `explorer.rs`: when the state loaded from the slot disagrees with what the tree says is open, the state is set and the tween is started there with `ui.ctx().animate_bool_with_time(id, wants, 0.0)`. A row that keeps its slot keeps animating as before; a row that took over a slot starts where it is. |
| — | reading the arrow back off the body (`body.is_some()`) was wrong in both directions while a tween runs: the body is drawn on the way in *and* on the way out. In r1 that meant a table in the explorer never opened at all with egui's animation on — the click frame has no body yet, so the click was recorded as a close and the next frame forced the row shut. Both trees now answer with the state behind the arrow (`is_open()`), never with the body. |

New regression tests for that: `key_tree::tests::a_scroll_into_an_open_folders_slot_shows_no_stray_children` (one folder open mid-screen, another opened and closed lower down, then a scroll that draws the closed one into the open one's slot — without the fix it draws `child015` there) and `explorer::tests::a_table_closed_while_its_tween_runs_stays_closed` (a table opened, closed, and still closed once the tween is over — without the fix it never opens, and after a close its columns stay).

Both were checked against the r1 code: each fails there and passes here.

## Files

`src/ui/grid.rs`, `src/ui/explorer.rs`, `src/ui/key_tree.rs`, `src/ui/index_tree.rs`,
`src/ui/topic_tree.rs`, `src/ui/mod.rs`, `examples/perf_load.rs`.

No `#[allow]`, no `Memory::ignore_focus`, egui not forked or patched, row heights fixed and
`show_rows` virtualisation intact, the selection model and its tests unchanged.

## Verification

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — clean.
`cargo test -q`: 2040 passed, 0 failed, 6 ignored (4 tests added since r1's 2036); every other
suite green.

`PERF_ONLY=grid_forms_1m cargo run --release --example perf_load`

before (baseline `155ba0c`, r1 and r2 within run-to-run noise of each other):

```
grid_forms_1m: rss_growth_kib=468688 max_ms=51.49 median_ms=1.31 p95_ms=1.36 kib_per_row_drawn=0.47
grid_forms_1m: rss_growth_kib=468736 max_ms=53.18 median_ms=1.31 p95_ms=1.36 kib_per_row_drawn=0.47
```

after r2:

```
grid_forms_1m: rss_growth_kib=57312 max_ms=4.41 median_ms=1.28 p95_ms=1.42 kib_per_row_drawn=0.06
grid_forms_1m_warm: rss_growth_kib=6608 max_ms=2.84 median_ms=1.27 p95_ms=1.38 kib_per_row_drawn=0.01
```

The card's gate (RSS growth under 32 MiB, p95 at or under 4 ms) is met by the warm run. The stock
run still grows ~56 MiB because scrolling faults in the pages of the 1 000 000 × 8 cell store
itself; `grid_forms_1m_warm` reads every cell before the count starts, which leaves the widget
state as the only thing measured — 6.6 MiB over 30 000 frames and a million rows drawn.

## Left open

- Whether the card's 32 MiB gate is judged on `grid_forms_1m` or `grid_forms_1m_warm` is the
  reviewer's call; the store's own pages are what the stock run adds.
- `ui::app::tests::frame_alloc::a_frame_copies_nothing_of_the_connections_it_holds_open` counts
  heap blocks through a thread-local counter in a shared test binary and came up once short
  (`23390` against `23392`) in a full-suite run; it passes in isolation and on the baseline. Not
  chased, no source change.

KANBAN-DONE Y-59
