# R-06 — implement report (round 1)

Branch `R-06`, commits `c6e5a0c` (helper + call sites) and `df69fce` (tests).

## What changed

| File | Change |
| --- | --- |
| `src/ui/theme.rs` | new `pub fn icon_button(ui, icon: &str, name: &str) -> Response` — `Button::new(icon).small()`, `on_hover_text(name)`, `Response::widget_info(WidgetInfo::labeled(Role::Button, ui.is_enabled(), name))`. Test: glyph is what is drawn, the name is not on the face, the name is the hover text. |
| `src/ui/app/view.rs` | consts `SETTINGS_NAME = "Settings"`, `CLOSE_RESULT = "Close result"`, `PIN_RESULT = "Pin result"`; the two gears, the pinned-set mark and the pin button go through `theme::icon_button`. |
| `src/ui/tabs.rs` | `CLOSE_TAB = "Close tab"`, `NEW_TAB = "New tab"`; tab close and the `+` button use the helper. |
| `src/ui/filter_bar.rs` | `REMOVE_FILTER = "Remove filter"`; chip mark uses the helper. |
| `src/ui/history.rs` | `FAVORITE = "Favorite"`, `UNSTAR = "Remove favorite"`; the star button gets hover text + the same `widget_info` name. |
| `src/ui/app/tests/accessibility.rs` (new) | kittest harness on `App::with_env` (in-memory store, fake keychain) with a tab holding a result set, a pinned set, a filter chip and a starred history row: walks the AccessKit tree and asserts no `Button` label is only U+E000–U+F8FF; second test clicks `get_by_label("Settings")` and asserts the settings window is on screen. |
| `src/ui/app/tests/mod.rs` | `mod accessibility;`, `SETTINGS_NAME` imported. |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings, `888 passed; 0 failed; 5 ignored` (was 885 — three new tests).

Mutation checks (each reverted after): dropping `widget_info` from `icon_button` fails the tree
test with `["\u{e270}", "\u{e4f6}", "\u{e4f6}", "\u{e4f6}", "\u{e3e2}"]` and the Settings test with
"No nodes found matching the query"; dropping it from the history star fails with `["\u{e46a}"]`;
dropping `on_hover_text` fails the theme test.

## Deviations from the brief

- `egui::Role::Button`, not `egui::WidgetType::Button`: the alias is deprecated in egui 0.37 and
  `-D warnings` rejects it. Same value.
- The history star does not call `theme::icon_button`: its glyph's colour is the favorite state
  (`RichText::color` vs `.weak()`), which a `&str` icon cannot carry, and
  `starring_or_deleting_a_history_entry_writes_the_store_and_redraws_the_list` asserts the two
  rows' stars differ in colour. It names its button with the same `widget_info` call; the tree
  test covers it.
- The harness runs with `with_accessibility_check(false)`: kittest's own check also demands a name
  for the filter chip's operator combo box and value box, which are not buttons and not this card.

## Left open

- The connected branch of the connection bar (second gear) is not drawn in the harness — the app
  has no open connection there. Same helper, same name const as the covered gear.
- The filter chip's combo box and value box still have no accessible name; kittest would flag them
  if its check were on. Out of R-06's scope (icon-only buttons).

KANBAN-DONE R-06
