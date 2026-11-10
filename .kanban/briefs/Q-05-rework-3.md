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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# Q-05 review — test-coverage (r2)

`cargo test -q`: 645 passed.

## r1 findings

1. Cancel/Escape — fixed (`cancel_and_escape_close_the_form_without_saving`).
2. Padded index — fixed in behaviour and test (`" 7 "` → `Some("7")`, `"  "` → `None`) — but see new finding A.
3. `bar_text` white branch — fixed (dark fill case added).
4. Kind switch via UI both ways, typed port kept, saved profile — fixed (`the_kind_selector_moves_a_default_port…`, `a_saved_profile_switches…`).
5. Colour picker wiring — fixed (`the_colour_picker_writes_its_colour_into_the_profile`).

## New defect introduced by the fix

A. src/ui/profiles.rs:123,194,256 — the fix moved the database text into a per-frame local (`let mut database = self.profile.cfg.database.clone()…`) that is only written back on Save. egui re-creates it from `profile.cfg.database` every frame, so what the user types is dropped on the next frame; the field cannot be edited in the real form and Save then stores `None`. The tests mask it: `typed_database` (profiles.rs:726) sets `profile.cfg.database` directly and never types into the field. Needs a test that types into the Database field through events (text event after focusing it, then Save) and asserts the saved value; the code must keep the text across frames.

B. src/ui/profiles.rs:569 (`validate_redis`) — host-empty and port-0 checks were copied from `connect::validate`, and the Redis versions of `port_zero_is_rejected` / blank host were dropped from connect.rs; no Redis test covers either refusal now. Add a Redis case for a blank host and port 0 in profiles.rs.




