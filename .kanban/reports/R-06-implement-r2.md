# R-06 — implement report (round 2)

Commit `81a38d8` on branch `R-06`. Round 1 stands (`c6e5a0c`, `df69fce`); this round answers the
test-coverage review (architecture and code-guidelines accepted, their notes were "no change
needed").

## What changed

| File | Change |
| --- | --- |
| `src/ui/app/tests/accessibility.rs` | fixture now opens a connection and seeds the query log in the store; the walk asserts every expected name is present and no label is glyph-only; the settings check uses the window node. |
| `src/ui/app/tests/mod.rs` | dropped the `SETTINGS_NAME` import — the test spells the names out. |
| `src/ui/theme.rs` | the hover step queries `get_by_role_and_label(egui::Role::Button, "Settings")`. |

No production code changed this round.

## Findings → what was done

| Finding | Fix |
| --- | --- |
| walk asserted only absence of glyph-only labels; vacuous if the fixture stops drawing a button; AC2 names tested nowhere | `every_icon_button_of_the_window_carries_its_name` asserts the eight names `Settings`, `Close tab`, `New tab`, `Remove filter`, `Close result`, `Pin result`, `Favorite`, `Remove favorite` are all button labels in the tree, then that no button label is only U+E000–U+F8FF. Names are literals in the test, so renaming a `CLOSE_TAB`/`CLOSE_RESULT`/`REMOVE_FILTER`/`PIN_RESULT`/`FAVORITE`/`UNSTAR` constant fails it. |
| connected-bar gear (`view.rs:233`) untested — fixture never connected | fixture pushes a link (`new_link` on a worker handle whose channels are dropped, `session.server` and `session.context` set) and binds the tab to it, so the tree holds the connected gear. |
| star's two names and the unstarred state untested | the fixture records `SELECT 1` and `SELECT 2` in the store under the connection's key and stars one; the app reads the log back, so both `Remove favorite` (starred row) and `Favorite` (plain row) are in the tree and asserted. |
| "settings window is on screen" proved by the label `New` | now the window node itself: `role() == Role::Window && label() == "Settings"`. The `settings_open` state assert is gone, the node subsumes it. |
| `icon_button` test did not check role `Button` | `get_by_role_and_label(egui::Role::Button, "Settings")`. |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings, `888 passed; 0 failed; 5 ignored`.

Mutation checks (each reverted after):
- connected gear back to `ui.button(SETTINGS)` → both accessibility tests fail (`Settings is a named
  button: [... "\u{e270}" ...]`).
- `CLOSE_TAB` value changed → `Close tab is a named button: [... "Close this tab" ...]`.
- `icon_button` label role changed to `Role::Image` → the theme test fails on the role query.
- (round 1, still true) dropping `widget_info` or `on_hover_text` fails the tree test / theme test.

## Left open

- The other gear — the "Not connected" one at `view.rs:173` — is now the call site the harness does
  not draw; the fixture is connected. Same helper, same name const; covering both would need two
  fixtures.
- The filter chip's operator combo box and value box still carry no accessible name; kittest's own
  check would flag them, so the harness runs `with_accessibility_check(false)`. Not buttons, not
  this card.
- The history star still names its own button instead of calling `theme::icon_button` (its glyph's
  colour is the favorite state, which a `&str` icon cannot carry); both reviewers called it taste,
  no change. It is covered by the tree walk.

KANBAN-DONE R-06
