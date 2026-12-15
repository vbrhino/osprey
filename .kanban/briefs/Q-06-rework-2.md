# Q-06 — Connection bar with a pill instead of the coloured bar

You implement card Q-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Redesign `show_connection` in `src/ui/app/view.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md` (section Look).

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- `crate::ui::theme::pill`, `crate::ui::profiles::profile_color`, `crate::ui::icons`.

## Boundaries
`src/ui/app/view.rs` and its tests in `src/ui/app/tests/`.

## Acceptance criteria
- [ ] the bar uses the normal panel fill; it shows `pill(environment label, profile_color)`, the profile name, the database, a `READ ONLY` chip with the LOCK icon on read-only profiles, the confirm-writes toggle, the server version in weak text, Disconnect and a GEAR settings button
- [ ] a production profile draws a 2 px line in its colour along the bottom of the bar; other environments do not
- [ ] the bar text helpers that tests use keep their results, or their tests are updated to the new text with the same bug each catches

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
# Q-06 review — test-coverage (r1)

Ran `cargo test -q`: 668 passed, 0 failed.

Findings:

- src/ui/app/tests/connection.rs:~320 (`the_bar_names_the_connected_profile_and_its_read_only_state`) — the pill's colour is never asserted. Only the text "acc" is checked, so `theme::pill(ui, label, wrong_color)`, or the plain `panel_fill`, would still pass. AC1 says `pill(environment label, profile_color)`. A custom `profile.color` taking precedence over the environment colour is also untested on the bar. Why it matters: the colour is the whole point of the pill. Assert on `colored()` or `rects()` that the pill carries `profile_color`.
- src/ui/app/view.rs:180 / tests — the confirm-writes toggle on the bar has no test. Not its presence (only drawn when a database is known), not its label ("Confirm writes: on/off"), and not that a click calls `toggle_confirm_writes`. `catalog.rs:656` covers the tree's toggle, not the bar's. Dropping the toggle or inverting `writes_confirmed` would pass the suite. AC1 lists it. Why it matters: it guards writes, and the diff restructured its condition (`has_database &&` moved into `if let Some(database)`). Assert the label appears with a database and is absent without one, for both states.
- src/ui/app/tests/connection.rs:`only_a_production_profile_lines_the_bar_in_its_colour` — only Test is checked as a negative. Local, Dev and Acceptance are not. A `!= Local` mistake would pass. Loop over `Environment::ALL` minus Production. Also not tested: a production profile with a custom `color` gets the line in that colour (it follows from `profile_color`, but nothing pins it).
- AC1 "the bar uses the normal panel fill" — no test. The frame fill is `panel_fill`, and the old test (`..._filled_with_the_environment_colour`) is gone without a replacement that asserts the opposite. A regression back to the environment fill is caught only indirectly: the production test requires exactly one rect with `profile_color`, so it would fail for production, but not for other environments (the negative check is on Test, and it does catch it there). Low risk; mention only.
- Removed `the_bar_text_stays_readable_on_every_environment_colour` together with `bar_text`. That is consistent with AC3 (the helper is gone, the bug is gone: text is no longer drawn on a coloured fill). No finding.
- `the_bar_shows_the_server_line_in_weak_text` compares against `Style::default()` colours. This is fine for the test harness, but the strong-text assertion for the profile name is trivia-adjacent (it restates `.strong()`). Minor, not blocking.
- `profile_label` changed (the environment suffix was dropped). It is covered through `names(&drawn, "clients / example")` and `names(&drawn, "example")`; the empty-folder case is covered. OK.




