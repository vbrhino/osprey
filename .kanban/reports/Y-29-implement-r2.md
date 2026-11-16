# Y-29 — implement report (r2)

Round 2 on the review of r1. One commit on top of `57d00fe`:

```
0202c6b Y-29: review r1 — one transaction for the save, one writer per setting, the menu's own switches and marks pinned
```

Files touched: `src/store/settings.rs`, `src/ui/app.rs`, `src/ui/app/panels.rs`,
`src/ui/app/view.rs`, `src/ui/conn_tree.rs`, `src/ui/app/tests/mod.rs`,
`src/ui/app/tests/preferences.rs`.

## Findings taken

**architecture**

| finding | now |
| --- | --- |
| five upserts, no transaction | `set_preferences` runs in one `unchecked_transaction` and commits at the end: the next start sees the whole choice or none of it |
| `RECENT` private while its siblings are `pub(super)` | `pub(super)` |
| text size applied at two sites, outside the save | one `App::apply_text_size(ctx)` (view.rs) that reads `preferences.text_size`; called by the `Text size` menu and by `start` before the first frame |

**code-guidelines**

| finding | now |
| --- | --- |
| `Store::tree_view` / `set_tree_view` had no production caller | `preferences()` reads the view through `tree_view()`; the app's view choice writes through `Store::set_tree_view` — the `View options` of a row and the `Tree` submenu both call `App::set_tree_view` (moved to view.rs, panels.rs calls it). One key, one writer, no duplicated SQL: both go through `put_setting` |
| `apply_size` inline in the click handler, `save_preferences` and `App::new` each apart | one `apply_text_size` helper, as above |
| clicking the already-chosen radio re-saves five keys | `save_preferences` and `set_tree_view` return early when nothing changed |
| every change rewrote all five keys | the view choice writes its one key; the switches and the size save the group, in one transaction |
| test closures rebuilt three times, row pitch inferred from other labels | one `shapes()` frame helper; `window()` is `text_of(shapes())`; `under()` and the pitch inference are gone |
| temp dir only cleaned on success | `StoreDir` guard: `Drop` removes the folder, also when an assert fails |

**test-coverage** (the `rework`)

| finding | now |
| --- | --- |
| 1. `Sticky path` never switched off through the menu at app level | new `switching_off_sticky_path_in_the_menu_takes_the_pinned_path_off_the_tree`: a 120-table tree, wheel-scrolled past its headers, the caret of the pinned path found inside the connections panel, then gone after the menu switch, and saved |
| 2. restart saved only view and size | the restart test also switches `Row counts` off, asserts it comes back off, and that the restarted app draws its tree without the counts |
| 3. the menu's own checked state never asserted | `marked()` now runs on the `Preferences ▸ Tree` submenu: after choosing Filtered, and after a restart on the same store file |
| 4. text size asserted as a hard-coded tuple | asserts ordering Compact &lt; Normal &lt; Big for body and monospace, the spacing and indent of Compact, and a Big → Compact → Normal return that lands exactly on what an app that never chose a size starts with |
| 5. long-list test only proved the end was reachable | renamed `the_last_row_of_a_long_list_ends_where_the_list_does_under_every_text_preset`: the last row's bottom is not below the scroll area's bottom edge (the scroll bar's) and no more than one row pitch above it |
| 6. `All settings…` claimed the gear's window without the gear | `all_settings_in_the_menu_opens_the_same_window_as_the_gear`: clicks the gear of the connection bar in a frame that draws the bar, and compares the window it opens with the one the menu opened |
| 7. `Recent` found by pixel pitch, could click the wrong row | menu entries are found by exact galley text (`entry_center`): a menu entry carries no glyph, so `Recent` in the menu and the tree's ` Recent` branch can no longer be confused |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

FMT OK, clippy clean, `cargo test -q`: **1692 passed, 0 failed, 6 ignored** in the lib, integration
suites green (3 / 108i / 19i / 31i / 3+13i / 2 / 7 / 16). The live SQL suite was not run: the card
touches no query.

## Left open

- `TextSize::ALL` lists `Compact / Normal / Big` (the card's order); the architecture's Preferences
  table lists that group default-first. One-line change in `TextSize::ALL` if the table is binding.
- `Sticky path`, `Row counts` and `Recent` sit inside the `Tree` submenu, following the
  architecture's grouping.
- The transaction is not covered by a test: a write failing halfways cannot be provoked without a
  fault injector.
- Pre-existing flake, not fixed here: `ui::app::tests::tree::alt_enter_in_the_palette_shows_the_object_in_the_tree`
  asserts the reveal light, which fades over `LIT_MS` = 2 s of wall clock (`explorer.rs`), and the
  app feeds that clock from `now_ms()`. It failed 2 of 3 full runs while my new tests drew a 300-row
  tree; with 120 rows the suite is back to 4.02 s and has passed every run since (8 consecutive).
  Making it deterministic needs a clock the test can pin in `TreeLook.now_ms` — Y-28's reveal,
  outside this card.

KANBAN-DONE Y-29
