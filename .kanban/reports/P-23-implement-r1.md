# P-23 — implement r1

Branch `kanban/P-23`, commit `c0a533c` ("P-23: editor tabs with their own results and pinned sets").

## Changed

- `src/ui/tabs.rs` (only file, +530): `Tab` (title, editor, sets, status, plans, pinned), `Tabs`
  (private `tabs`, `active`, `running: Option<(usize, u64)>`, plus `renaming`/`draft` for the inline
  rename), and the exact public signatures from `architecture.md`: `new`, `active`, `add`, `close`,
  `select`, `start`, `running`, `finish`, `pin`, `saved`, `show_bar`. Private helpers `new_tab` and
  `default_title`. 13 tests in `mod tests`.

Behaviour notes:

- `close` keeps `active` and `running` on the same tabs when a tab on the left is removed (index
  shift), clears `running` when the running tab itself closes, and replaces the only tab with a
  fresh empty one.
- `start` clears `sets`/`plans` and sets `Status::Running { rows: 0 }`; `pinned` and the editor are
  left alone.
- `pin` titles the copy `Result {set_index} — HH:MM` (local clock, `chrono::Local`).
- `show_bar`: `selectable_label` per tab (click shows, double-click renames inline in a `TextEdit`
  with `char_limit`, committed on Enter or lost focus, empty title ignored), `×` closes, `+` adds,
  `egui::Spinner` after the title of the running tab.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no diff, clippy `Finished` with no warnings, `cargo test -q` → 494 passed, 0 failed,
4 ignored (lib) + 43 ignored (live) + 2 passed (bench example). `ui::tabs` contributes 13 of the
lib tests.

## Open points

- `pin` uses the index as passed in the title, so the first set pins as `Result 0 — 14:32`, while
  `app.rs` labels its result tabs 1-based (`Result 1 (n rows)`). The card says `pin(i)` → `Result i`,
  so it is implemented literally; if the pinned tab should read `Result 1`, that is one line
  (`set_index + 1`) — functional review to call it.
- `Editor::show` keys its `TextEdit` on one persistent id (`sql-editor`). P-24 must draw only the
  active tab's editor per frame, or egui keeps one tab's cursor in another. Out of scope here
  (`ui/editor.rs`), noted for P-24.
- `Tab` has no constructor and no `Default` (not in the architecture list): P-24 opens a definition
  tab with `add()` and then sets `active().title` / `active().editor.set_text(..)`.
- `show_bar` is tested only for what it draws (every tab title, `×`, `+`); click/hover hit-testing is
  not simulated, per the brief's exemption of `show*`.

KANBAN-DONE P-23
