# Y-50 — implement r1

## Changed

| file | what |
|---|---|
| `src/ui/grid.rs` | `const FORM_SCREENS: usize = 4`; `Forms` gains `order: VecDeque<(u32,u32)> (keys, oldest form first)` and `Forms::keep_window(cells)`; `show_grid` counts the cells it lays out (`rows drawn × columns drawn`) and closes the window to `FORM_SCREENS ×` that at the end of every frame; `Forms::clear` and the format-change path clear both map and ring; a rebuilt form for a known key no longer re-enters the ring. New test `scrolling_keeps_forms_for_a_window_of_screens`. |
| `examples/perf_load.rs` | `grid_forms_1m` passes `formats` into the `GridView`, not only into `column_widths`. |

No LRU crate: the window is a ring of insertion order over the map, evicting from the front once per
frame. Bounded at ~5 screens at the peak inside a frame (4 screens kept + one frame's inserts).

## The scenario did not test the cache

`grid_forms_1m` as merged by Y-58 built **no forms at all**: it handed `GridView::default()`
(canonical formats) to `show_grid`, so `needs_form` was false for every integer cell. Probed on the
merged code: `Forms::of` called 312× per frame, 0 of them needing a form. The 456 MiB in
`~/Agent/ce/mssql-ui/perf-round.md` is therefore not the form cache. Fixed in `e7f211b`.

## Perf — `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load`

1 000 000 rows × 8 `int`, `Comma`, 600 pt per frame, 29 949 frames to the last row, same session:

| grid | RSS growth | median ms | p95 ms | max ms |
|---|---|---|---|---|
| `Forms` unbounded (before) | 1 538 592 KiB = 1.47 GiB | 1.45 | 1.91 | 271.2 |
| `Forms` windowed (after) | 452 960 KiB = 442 MiB | 1.38 | 1.75 | 177.5 |

First pair of the same A/B: 1 824 752 KiB / max 129.2 → 673 856 KiB / max 53.4. Run-to-run spread is
large (libmalloc), both pairs: the window takes ~60–75 % of the growth away, the form cache was
~1 GiB of the 1.5 GiB.

## Acceptance criteria

- [x] `Forms::built` still one build per visible cell over 10 frames — existing test
  `a_json_cell_is_detected_once_over_ten_frames` passes.
- [x] after scrolling past 10 screens the cache holds at most 4 screens — new test: 12 frames of
  800 pt over a 20 000-row set, screen = 45 cells, cache ≤ 180 (unbounded code: 445, test fails).
- [ ] `grid_forms_1m` RSS growth < 8 MiB, p95 ≤ 4 ms, no frame over 16 ms — **not met**, see below.

## Left open — the rest of the growth is egui's, not the grid's

`malloc_history` on the running scenario (bounded cache): one 200 MB block allocated from
`egui::Memory::focus.focus_widgets_cache` (`egui-0.37.0/src/memory/mod.rs:537`, inserted at `:661`
per focus-interested widget, only pruned inside `find_widget_in_direction`, i.e. on Tab/arrow focus
navigation). One `Rect` per widget id ever drawn; every grid cell is a widget with its own id, so a
scroll through 1 M rows accumulates ~8 M entries. `ctx.clear_animations()` changes nothing.

Same scroll driven straight through `Context::run_ui` (no kittest harness): +446 MiB, max 89 ms —
so the harness's accesskit node tree adds another ~200 MiB on top of egui's own per-id map. The
frame spikes are the rehash of that map, not the form cache.

Owner decision needed for the last criterion: upgrade/patch egui, or have the grid release the ids of
rows that left the window (`Memory::ignore_focus` is public), or accept the egui cost and re-cut the
criterion. All of that is outside `src/ui/grid.rs`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

green: fmt ok, clippy `-D warnings` clean on `--all-targets`, 2005 lib tests + all other suites pass
(`cargo test -q --example perf_load` 6/6). No query touched, so the live SQL suite was not run. The
release-only sort perf test did not fail in this run.

Commits: `f80a180` (grid), `e7f211b` (perf example). Not pushed.

KANBAN-DONE Y-50
