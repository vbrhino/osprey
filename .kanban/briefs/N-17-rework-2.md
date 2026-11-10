# N-17 — Connection manager: folders, environments, profiles

You implement card N-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/profiles.rs` exactly as in `.kanban/architecture.md`.

## Constraints
- Private state: `profiles: Vec<Profile>`, `selected: Option<i64>`, `form: Option<Form>` (private struct:
  `profile: Profile`, `password: String`, `confirm_delete: bool`, `error: Option<String>`), `error`.
- Layout: two columns (`ui.columns(2, ..)`): left the grouped list + `New`/`Edit`/`Delete`/`Connect`
  buttons, right the form when open. Environment as an `egui::ComboBox` over `Environment::ALL`.
- The password `TextEdit` uses `.password(true)`; the field is cleared after `Save`.
- Tests: `grouped` ordering (incl. the empty folder) and `environment_color` distinctness. The form is
  drawing code (exempt); keep its action mapping a few lines inside `show`.

## Pointers
- `src/ui/connect.rs` (current form: fields, `validate`), `src/store/profiles.rs`.

## Boundaries
Only `src/ui/profiles.rs`.

## Acceptance criteria
- [ ] `grouped` returns folders sorted, each with its profiles by environment then name; an empty folder name sorts first as `(no folder)`
- [ ] list: per folder a collapsing header; per profile a row `name · env label` with a coloured env chip and a `RO` mark when read-only; double-click or `Connect` → `Connect(profile)`
- [ ] `New` opens an empty form with `read_only` **on**, environment `Local`, port 1433, host empty, `trust_cert` and `encrypt` on
- [ ] `Edit` opens the selected profile; the password field is empty and means `keep the stored password`; typing one → `Save { password: Some(..) }`, else `password: None`
- [ ] `Save` validates with `crate::ui::connect::validate` plus a non-empty name; a failure shows in red and returns nothing
- [ ] `Delete` asks a confirmation in the form (`Delete <name>?` Yes/No) before returning `Delete(id)`
- [ ] `environment_color`: Production red, Acceptance orange, Test yellow, Dev green, Local grey; distinct from each other
- [ ] `set_error` shows a message (e.g. a keychain or connect failure) under the list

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

### architecture
# N-17 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/profiles.rs` (+490). `ui/mod.rs` already had `pub mod profiles;`. No `Cargo.toml`, no other module. Public signatures (`ProfileAction`, `ProfileManager::{new,set_profiles,set_error,show}`, `grouped`, `environment_color`) match `architecture.md` exactly. No threads, no blocking, no store/keychain calls: pure UI state, as specified. `cargo fmt --check && cargo clippy --all-targets -D warnings && cargo test -q`: green.

## Findings

- `src/ui/profiles.rs:17` — `#[derive(Clone, Debug, PartialEq)]` on `ProfileAction` derives a `Debug` that prints `Save { password: Some("…") }` in clear text. — `architecture.md` (Local store) requires that no panic, log or `{:?}` leaks a password; `ConnConfig` hand-writes its `Debug` for exactly this reason (`conn/config.rs:6`). The spec declares `ProfileAction` with no derives, and nothing in this card (tests included) uses `Debug`/`Clone`/`PartialEq` on it, so the derive adds a leak path for N-19 (`app.rs`) to step into with a `{:?}` or an `assert_eq!` failure message. Fix: drop the derives, or hand-write `Debug` redacting `password` as `ConnConfig` does.
- `src/ui/profiles.rs:146-151` (minor, non-blocking) — `Delete` stays enabled while a form is open and `open_form(true)` replaces it, silently discarding an unsaved `New`/`Edit`. `Edit`/`New` are disabled while a form is open; `Delete` is not, which is inconsistent. Disable it on `form_open` too, or keep the form and only set `confirm_delete` when it edits the selected profile.





### test-coverage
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



