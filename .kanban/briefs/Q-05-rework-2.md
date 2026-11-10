# Q-05 — Profile form: kind, colour, modal window

You implement card Q-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Extract the edit form of `ProfileManager` into `ProfileForm` (shown as a modal `egui::Window` from
`show(ctx)`), add kind and colour, and the colour helpers, as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`.

## Constraints
- Keep `ProfileManager`'s public API; inside, it opens a `ProfileForm` for New/Edit and turns
  `FormAction::Save` into its existing `ProfileAction::Save`.
- Colour picker: `egui::color_picker::color_edit_button_srgb`.
- Use `crate::ui::theme::pill` for the preview.
- Testable logic (port default on kind switch, Redis database validation) goes in private fns tested
  through the public form behaviour or `pub(crate)` helpers; no test of private helpers.

## Pointers
- `src/ui/profiles.rs`, `src/ui/connect.rs` (`validate`), `src/store/profiles.rs`.

## Boundaries
`src/ui/profiles.rs`; `src/ui/connect.rs` only if validation must know the kind.

## Acceptance criteria
- [ ] `environment_color`: local `#8a8f98`, dev `#3fb950`, tst `#e3b341`, acc `#f0883e`, prod `#f85149`
- [ ] `profile_color` returns the profile's colour when set, else the environment colour (tested both ways)
- [ ] the form has a Kind selector (SQL Server / Redis); switching kind on a new profile changes a port still at the other kind's default (1433 ↔ 6379) and leaves a typed port alone (tested on the pure helper behind it)
- [ ] the form has a colour picker with a `Default` button that clears the colour; the pill preview next to it shows the result
- [ ] for Redis the labels read `Database index` and `User (ACL, optional)`; `Trust certificate` and `Encrypt` stay (they mean TLS)
- [ ] Save validates as before; for Redis a database that is not empty or a number 0–15 is refused with a message (tested)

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
# Q-05 review — test-coverage (r1)

`cargo test -q`: 644 passed. All acceptance criteria have a test; gaps below.

## Findings

1. src/ui/profiles.rs:269 / :111 — `FormAction::Cancel` (Cancel button, and modal close via Esc/click-outside) has no test — a Cancel that keeps `manager.form` open, or one that returns a Save, goes unnoticed; Cancel is half of the new `FormAction` contract.
2. src/ui/connect.rs (`validate_index`) + src/ui/profiles.rs:~240 — `" 7 "` passes validation (trimmed) but the form only drops blank databases, never trims; the saved database stays `" 7 "`. No test covers a padded index through Save. Either trim on save or refuse; add the test that pins the choice.
3. src/ui/app/tests/connection.rs:354 — `the_bar_text_stays_readable_on_every_environment_colour` now only asserts BLACK; the WHITE branch of `bar_text` has no test left, so `bar_text` returning BLACK always passes. Add one direct case with a dark colour.
4. src/ui/profiles.rs (`the_kind_selector_carries_the_form_to_the_other_default_port`) — only the Mssql→Redis click is driven through the UI; the typed-port-survives path is tested on the helper only (as the card allows), but the form switches the port also on an existing profile (`id: Some`), while the card says "on a new profile". No test pins either reading (edit of a saved Redis profile on 6379 → Mssql).
5. src/ui/profiles.rs (colour picker) — nothing drives the picker itself: that a change sets `profile.color = Some(..)` and that an untouched swatch leaves `None` (the `.changed()` guard). `a_picked_colour_is_saved_with_the_profile` sets the field directly, so it does not cover the picker wiring. Low risk: the untouched case is partly covered by `an_edit_keeps_the_stored_password…` (colour stays `None`).

## Test value

- `a_debug_of_a_save_never_prints_the_password`, `the_form_covers_the_list_it_came_from`, `switching_kind_moves_a_default_port…`, Redis validation tests: each catches a concrete bug. No redundant tests found.




