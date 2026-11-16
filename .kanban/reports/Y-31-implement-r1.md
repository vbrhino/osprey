# Y-31 — implement, round 1 (continuation)

Resumed on the two existing commits; did not start over. Verified every acceptance criterion
against the code and tests, found one gap in the gutter, fixed it, re-ran verification.

## Commits on the branch

- `a1d0069` Y-31: editor preferences in the store, the Preferences menu and the editor
- `951dc27` Y-31: gutter, wrap and tab-width tests for the editor, and the editor size in the app
- `baf9d0d` Y-31: the gutter numbers only the lines the editor shows, from the galley it drew ← this round

## Files changed (whole card)

- `src/store/settings.rs` — `EditorFontSize` (Normal 13 / Small 11 / Big 16 pt, `ALL`/`label`/`parse`/
  `entry`/`points`), `TabWidth` (4/2/8, `spaces()`), `EditorPrefs` (font_size, line_numbers on,
  wrap off, tab_width 4), `Preferences::editor`, four `app_settings` keys
  (`editor_font_size`, `line_numbers`, `wrap_lines`, `tab_width`) read in `preferences()` and written
  in one transaction by `set_preferences()`; unknown stored values fall back to the default.
- `src/ui/app/view.rs` — `Preferences ▸ Editor` submenu (`EDITOR`, `LINE_NUMBERS`, `WRAP_LINES`):
  font size and tab width as marked choices, line numbers and wrap as checkboxes; every choice
  saves at once.
- `src/ui/app/panels.rs` — the active tab's editor gets `set_prefs(self.preferences.editor)` before
  `show`, so the choice applies to every editor every frame.
- `src/ui/editor.rs` — `Editor::set_prefs`; the editor draws in `FontId::monospace(font_size.points())`
  instead of the style's monospace; the layout cache now keys on the font as well as kind, text,
  pixels-per-point and wrap width; wrap off lays out at `f32::INFINITY` inside a horizontal
  `ScrollArea`, wrap on at the editor's width; a line-number gutter (`gutter_width` sized for the
  largest number, `paint_line_numbers` walking the galley's rows, one number per logical line on its
  first visual row, weak colour); Tab with the popup closed expands a snippet, else visits a tab stop,
  else inserts `tab_width` spaces.
- Tests: `src/ui/editor.rs` (gutter aligned per line, wrapped line numbered once with the lines below
  it following, off removes the gutter and the strip of space, wrap off scrolls sideways / on breaks at
  the width, Tab inserts the chosen width and a snippet still comes first, tall buffer numbered only
  where shown), `src/ui/app/tests/preferences.rs` (restart reads the four choices back; `Big` draws
  the editor larger and leaves the grid cell and the tree row the same size), `src/store/settings.rs`
  (round-trip of the editor prefs, unknown values fall back).

## What this round changed

`src/ui/editor.rs`:

- `paint_line_numbers` now walks `output.galley` (the galley actually drawn, same source as
  `galley_pos`) instead of the layout cache, and paints a number only when its row meets
  `ui.clip_rect()`. The editor's panel is `exact_height(260.0)` and a `TextEdit` grows to its
  content, so a long buffer hangs below the panel; before this every line of it cost a text shape
  per frame.
- Test `a_buffer_taller_than_the_editor_is_numbered_only_where_it_is_shown`: 40 lines in a 260-point
  window — fewer numbers than lines, running from 1 without a gap, at least the 12 desired rows.
  Without the clip test it draws all 40 (checked by reverting).
- Test helper `Shown` gained `in_window(.., height)` so a buffer can be taller than its editor.

## Acceptance criteria

| Criterion | Where |
|---|---|
| line numbers on: gutter 1..n aligned to the lines, also when they wrap (one number per logical line); off draws none | `the_gutter_numbers_every_line_of_the_buffer_on_its_own_row`, `a_wrapped_line_keeps_one_number_and_the_lines_below_it_follow`, `switching_line_numbers_off_takes_the_gutter_out_of_the_editor` |
| wrap off scrolls a long line sideways, on wraps at the editor width | `wrap_off_runs_a_long_line_out_of_the_editor_and_on_breaks_it_at_its_width` (wheel over the editor moves the line left) |
| Tab width 2 inserts two spaces, snippet Tab still first | `tab_inserts_the_chosen_width_and_a_snippet_still_comes_first` (2/4/8, then `sel` → `SELECT \nFROM \nWHERE `) |
| `Big` enlarges the editor without touching grid or tree text | `the_editor_font_size_draws_the_editor_bigger_and_leaves_the_grid_and_the_trees_alone` |
| settings round-trip and survive a restart; colouring and bracket matching still work | store round-trip + `a_restart_comes_up_with_the_saved_preferences_and_their_text_size`; the 73 existing editor tests (colouring, bracket match, completion, snippets) pass |

Note on the word "kittest": the gutter and wrap checks are drawn-shape assertions on a real
`egui::Context` frame — the style the ~70 existing tests in `src/ui/editor.rs` use (`egui_kittest`
is only used for layout/tree harnesses elsewhere). They assert painted galley rows and text shapes,
not internal state.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt clean, clippy clean with `-D warnings`, `1718 passed; 0 failed; 6 ignored` in the lib
suite plus all integration suites passing (3, 3, 2, 7, 16). The release-only sort perf test did not
fail in debug. The live SQL suite was not run: the card touches no query.

## Left open

- Nothing blocking. Two things a reviewer may want to weigh:
  - Tab now always takes focus-handling over the editor: with the popup closed it always inserts the
    chosen indent (or expands a snippet / visits a stop), so Tab no longer moves focus out of the
    editor. That is what a tab width setting implies; the old test that asserted "Tab does nothing
    after a quote or a dot" was rewritten to assert the indent.
  - Tab with a non-empty selection does nothing (no block indent). Not in scope.

KANBAN-DONE Y-31
