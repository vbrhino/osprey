# R-06 — Accessible names for icon-only buttons

You implement card R-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Icon-only buttons are announced as their raw glyph today (e.g. `\u{e270}`). Give each a name through one helper.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- Find them: `grep -rn "Button::new(icons::\|button(icons::\|SETTINGS" src/ui | grep -v /tests/`, plus
  `selectable_label`/`small_button` with an icon only.
- Accessible label: `response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), name))`.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/ui/**` call sites of icon-only buttons, `src/ui/theme.rs`, their tests.

## Acceptance criteria
- [ ] `icon_button(ui, icon, name)` shows only the glyph, sets the accessible label to `name` (`Response::widget_info`) and `name` as hover text
- [ ] names: close tab `Close tab`, close result `Close result`, filter chip mark `Remove filter`, pin `Pin result`, settings `Settings`; others: a short verb phrase
- [ ] a test walks the AccessKit tree of the app (egui_kittest harness on `App::with_env` with a tab showing a result set) and finds no `Button` whose label is only private-use characters (U+E000–U+F8FF)
- [ ] `Settings` is found by `get_by_label("Settings")` and opens the settings window

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# R-06 review — test-coverage, round 1

Ran: the 3 new tests pass (`cargo test --lib -- accessibility icon_button`, private target dir; the shared `~/.cache/mssql-ui-target` served a stale binary without the new tests). A scratch-copy probe shows the glyph walk does reach every icon button of the fixture: Settings, Remove favorite, Close tab, New tab, Remove filter, Close result, Pin result.

Findings:

- src/ui/app/tests/accessibility.rs:62 — `no_button_of_the_window_is_named_only_by_its_glyph` asserts only absence of glyph-only labels, never that the icon buttons exist. If the fixture stops rendering the pinned set, filter chip or starred row (side tab changed, layout change), the test passes vacuously. Assert that the walk finds the expected names (`Close tab`, `Close result`, `Remove filter`, `Pin result`, `Remove favorite`, `Settings`) — this also covers AC2, whose names are tested nowhere now: a typo or rename of any `CLOSE_TAB`/`CLOSE_RESULT`/`REMOVE_FILTER`/`PIN_RESULT` constant changes nothing the tests see.
- src/ui/app/view.rs:233 — the connected-bar gear (second `icon_button(SETTINGS…)` call site) is untested: the fixture is never connected, so only the "Not connected" gear at :173 is in the tree. Reverting this site to a bare glyph button would pass. Medium/low; needs a connected fixture, or a note accepting the gap.
- src/ui/history.rs:131 — the star builds its own button (coloured RichText) rather than `icon_button`; its two names (`Favorite`, `Remove favorite`) and the unstarred state are untested. The fixture has only a favorite row, so the `Favorite` branch is unexercised. Add a non-favorite row and check both names.
- src/ui/app/tests/accessibility.rs:91 — "settings window is on screen" is proved by label `New`; a weak proxy, but `settings_open` assert already carries the criterion. Acceptable; no action required beyond preferring the window title if it has one.
- src/ui/theme.rs:450 — `icon_button` test uses `get_by_label`, which does not check role `Button`; a regression to a non-button role would pass. Minor; assert `.accesskit_node().role()`.

Not a finding: the `+` tab button (`ADD`) is not a private-use glyph, so the walk cannot catch it; its name `New tab` is untested (covered by the names assertion above).



