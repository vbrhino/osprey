# Y-25 — implement, round 1 (continuation)

Round 1 timed out with the setting and both views built but untested. This round finished the
tests, fixed the one dead-code warning, and landed the perf-harness adaptation.

## Commits on `kanban/Y-25`

- `1e62dc6` (round 1) — `tree_view` setting on `app_settings`
- `89f7488` (round 1) — both views, chips, `View options` menu
- `7563b8e` (this round) — tests for both views, the menu and the chip rows; perf harness follows the flat list

## Changed this round

| File | What |
|---|---|
| `src/ui/explorer.rs` | `chip()` now draws an emptied chip weak through and through (glyph included), so a kind the filter emptied reads weak in the filtered view too, where a chip has no label. Six tests + helpers (`two_schemas`, `is_chip`, `chips_of_row`, `chip_on`, `chip_parts`, `defined`, `views_asked`). |
| `src/ui/app/tests/panels.rs` | app-level kittest for the menu + helper `chips_on`; imports `TreeView`. |
| `examples/perf_frames.rs` | (was uncommitted from round 1) harness drives `TreeCtx`, drops the `Tables` branch click, keeps the app's `KindChips` between frames. |

## Tests added

- `the_grouped_view_lists_the_kinds_its_chips_light_under_every_open_schema` — exact painted list:
  chips `Tables2 · Views2 · Procs1 · Fn1` (database totals), `dbo` open lists `Orders` then
  `RecentOrders` with no header row between, dark kinds absent; lighting `Procs` adds `new_order`.
- `the_filtered_view_lights_kinds_on_the_row_of_its_own_schema` — per-schema chips with per-schema
  counts, none for kinds a schema holds none of; on open only Tables is lit; the `Views` chip of
  `dbo` lights `dbo` and not `hr`.
- `a_filter_leaves_only_hits_and_draws_an_emptied_chip_weak` — both views: only hits drawn, the
  zero-count chip is drawn entirely in the weak colour, a chip with hits keeps its kind colour.
- `the_view_options_menu_picks_the_view_of_every_row` — `View options` present and last in the
  database, schema, table and view menus; its submenu holds both radio entries; picking
  `Filtered view` sends `ExplorerAction::SetTreeView(Filtered)`.
- `a_procedure_or_function_row_keeps_its_script_menu` — right-click on a procedure/function row in
  the flat list opens its menu; `Script definition` names that row.
- `every_row_of_a_mixed_list_is_as_tall_as_a_branch_row` — a procedure and a function sit as far
  apart as two tables, so the fixed-height windowing stays true for mixed lists.
- `choosing_filtered_view_in_a_tree_menu_saves_it_and_switches_every_tree` (app) — right-click a
  table → `View options` ▸ `Filtered view` writes `filtered` to the store, the grouped chip rows are
  gone, and both open connections' schema rows carry chips in the same frame series.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt --check` — clean
- `cargo clippy --all-targets -- -D warnings` — clean (the round-1 `Look::filtered` never-used
  warning is gone: the filtered-view tests use it)
- `cargo test -q` — 1653 passed, 0 failed, 6 ignored (lib); integration suites 3 / 3 / 2 / 7 / 16
  passed, live suites ignored
- live SQL suite not run: the card adds no query, data comes from Y-24's per-database contents list
- `PERF_ONLY=explorer_10k cargo run --release --example perf_frames` — p95 0.2 ms against a 4 ms
  budget, ok

## Left open

- Nothing in scope. The `View options` entry is not on the procedure/function menus (the brief
  lists table, view, schema and database menus only); they keep `Script definition` and, for
  procedures, `Script as`.
- The release-only sort perf test was not touched and did not fail in this run.

KANBAN-DONE Y-25
