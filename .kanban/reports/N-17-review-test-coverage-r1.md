# N-17 review — test-coverage (r1)

Scope: `git diff build...HEAD` = `src/ui/profiles.rs` only. `cargo test -q profiles`: 11 passed (3 new in this module).

Covered and sound: `grouped` folder order + `(no folder)` first (AC1), environment-then-name order (AC1), `environment_color` hues + pairwise distinct (AC7; a swapped arm fails the hue checks).

## Findings

- `src/ui/profiles.rs:363` (`new_profile`) — AC3 untested: no test asserts `read_only: true`, `Environment::Local`, port 1433, empty host, `trust_cert`/`encrypt` on. Matters: `read_only` defaulting to on is the safety point of the card; flipping it to `false` (or `..Default::default()` giving port 0) passes every test. Precedent: `connect.rs` `new_starts_from_the_local_defaults`.
- `src/ui/profiles.rs:383` (`validate`) — AC5 untested: nothing checks a blank or whitespace-only name is rejected, nor that a valid name still runs `connect::validate` (blank host/user). Matters: `is_empty()` without `trim`, or a dropped `connect::validate(&profile.cfg)` call, saves unusable profiles silently.
- `src/ui/profiles.rs:304` — AC4 untested: the password mapping (empty → `password: None`, typed → `Some(..)`) and the Edit form starting with an empty password (`Form::new`, line 43) live inline in `show_form` with no test. Matters: a regression to `Some(String::new())` overwrites the stored keychain password with an empty one on every edit. Fix: extract a pure `Form::save(&self) -> Result<ProfileAction, String>` (validate + password mapping) and test both branches, or drive the form headless as `editor.rs` tests do.
- `src/ui/profiles.rs:287-297` — AC6 untested: no test that pressing `Delete` only opens the confirmation and yields no action until `Yes`, nor that `No` returns nothing. Matters: a one-click irreversible delete would pass. Headless click precedent: `editor.rs` `click`/`show` helpers.
- `src/ui/profiles.rs:80` (`show`) — no "a frame without a press returns `None`" test (precedent: `connect.rs` `no_press_submits_nothing`). Matters: an action leaking every frame (e.g. `connect` set outside the click guard) would reconnect or resave continuously.

AC2 (row layout) and AC8 (`set_error` display) are drawing-only; exempt.

VERDICT: rework
KANBAN-DONE N-17
