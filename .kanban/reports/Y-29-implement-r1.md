# Y-29 — implement report (r1)

Branch `kanban/Y-29`, four commits on top of `01b4fdd`:

```
df125ea Y-29: Preferences and TextSize in the store, one key shared with the tree's View options
29d9f45 Y-29: apply_size — the Compact / Normal / Big text presets
058e105 Y-29: the tree switches ride TreeLook into every tree
57d00fe Y-29: the Preferences menu — tree switches and text size, saved and read back at the start
```

## What changed

**`src/store/settings.rs`**
- `TextSize` (`Compact` / `Normal` / `Big`, default `Normal`) with `ALL`, `label()`, `parse()`, `entry()` —
  same shape as `TreeView`.
- `TreeView::entry()` — the menu entry naming a view; `explorer.rs`'s private `view_entry` is gone, so the
  `View options` submenu and the Preferences menu name the views from one place.
- `Preferences { tree_view, sticky_path, row_counts, recent, text_size }` (`Copy`) with a `Default` of
  grouped / on / on / on / normal. Only Y-29's fields; Y-30/Y-31/Y-32 add theirs, as the architecture says.
- `Store::preferences()` / `Store::set_preferences(&Preferences)`. Keys: `tree_view` (the one Y-25 wrote —
  `set_tree_view` and `set_preferences` share it), `sticky_path`, `row_counts`, `recent`, `text_size`.
  Switches are stored `"on"`/`"off"`; a value never written, or text this build does not know, reads its
  default.
- The five `app_settings` reads/writes now go through the free helpers `setting` / `put_setting` /
  `flag` / `on_off` (they were five copies of the same two queries).

**`src/ui/theme.rs`** — `apply_size(style, TextSize)`: body+monospace 12 / 13 / 15 px, item spacing
(6,3) for Compact and (8,6) for the rest, indent 10 for Compact and 18 for the rest. Absolute, so a
preset always replaces the one before it. Row heights still derive from the body style and spacing.

**`src/ui/tree.rs`** — `TreeLook` and `TreeCtx` carry `sticky_path`, `row_counts`, `recent`
(`sticky_path` only to `TreeLook`: it is drawn by the panel, not the tree).

**`src/ui/explorer.rs`** — `Frame` reads the switches: the `Recent` branch is only drawn when `recent`,
the count at the right of a table row only when `row_counts`; `view_menu` uses `TreeView::entry()`.

**`src/ui/conn_tree.rs`** — the pinned path is drawn only when `look.sticky_path`; `TreeCtx` gets the
switches. Test helpers gained a `Switches`/`At` pair so a frame can be drawn with any combination.

**`src/ui/app.rs`** — `tree_view: TreeView` became `preferences: Preferences`, read from the store at
start; `start` puts the saved text size on the style before the first frame.

**`src/ui/app/view.rs`** — `show_menu` gains `Preferences` right of `File`: `Tree` ▸ `Grouped view` /
`Filtered view` (radio), separator, `Sticky path`, `Row counts`, `Recent` (checkboxes); `Text size` ▸
`Compact` / `Normal` / `Big` (radio); separator; `All settings…` → `settings_open`. `save_preferences`
applies the choice at once and writes the store (a refused write says so in the status line, the choice
still stands). The text-size choice also lands on the style the same frame.

**`src/ui/app/panels.rs`** — `set_tree_view` (the context menu's `View options`) now goes through
`save_preferences`, so both places write the one setting.

**`examples/perf_frames.rs`** — two new `TreeCtx` fields (outside the card's boundaries, needed to build).

## Tests

- `store::settings::every_preference_round_trips_and_a_missing_or_unknown_value_reads_its_default` —
  also pins that the menu and the tree's `View options` share one key.
- `ui::theme::the_text_size_presets_set_body_monospace_spacing_and_indent` — each preset over the one
  before it, so nothing of the previous preset survives and `Normal` comes back to what egui brings.
- `ui::app::tests::preferences` (new module, 5 tests): the menu switches the trees and the row's own
  `View options` marks the same view (the dot of the chosen radio); `Row counts` off and `Recent` off
  take their text/branch out of the tree and are saved; the text-size menu puts the preset on the style
  the window draws with; a restart on the same store file comes up with the saved choices and starts in
  the saved text size; `All settings…` opens the Settings window.
- `ui::conn_tree::switching_off_the_pinned_path_leaves_no_strip_over_the_list` and
  `a_long_list_reaches_its_last_row_under_every_text_preset` (a 500-row list scrolled to its last row
  under Compact, Normal and Big — the virtualisation follows the preset).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

FMT OK, clippy clean, `cargo test -q`: **1691 passed, 0 failed, 6 ignored** in the lib, plus the
integration suites all green (3 / 108i / 19i / 31i / 3+13i / 2 / 7 / 16). The live SQL suite was not run:
the card touches no query. (The local arbiter blocks `nc`, so the test servers were not probed.)

## Notes / left open

- `Text size` lists `Compact / Normal / Big` — the card's and the owner's order. The architecture's
  Preferences table lists that group default-first (`Normal / Compact / Big`); if the table is taken as
  binding for menu order, this is a one-line change in `TextSize::ALL`.
- `Sticky path`, `Row counts` and `Recent` sit inside the `Tree` submenu, following the architecture's
  grouping; the card's scope line could also be read as putting them straight under `Preferences`.
- `flag(store, name, default)` takes the default per switch, so Y-31's `Wrap lines` (default off) can
  reuse it.
- Pre-existing flake, not from this card: `ui::app::tests::tree::alt_enter_in_the_palette_shows_the_object_in_the_tree`
  failed twice in a full parallel run and passed in every later run and in isolation. It asserts the
  reveal light, which fades over `LIT_MS` = 2 s of wall clock; under load the run crosses that. It also
  passes on the base commit `01b4fdd`, and nothing here changes the reveal.

KANBAN-DONE Y-29
