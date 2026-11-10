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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# N-17 review — test-coverage (r2)

Scope: `git diff build...HEAD` (`b5a039e`, `66df61b`), `src/ui/profiles.rs`. `cargo fmt --check` clean, clippy clean, `cargo test --lib profiles` 19 passed.

r1 findings resolved: AC3 defaults (exact `Profile` equality), AC4 password `None`/`Some` + empty on Edit, AC5 blank name and `connect::validate` delegation, AC6 Yes/No gate, no-action-per-frame. Each new test fails on the bug its comment names; the `press` helper panics when a label is not drawn, so a disabled or missing button cannot pass silently.

## Findings

- `src/ui/profiles.rs:174-178` and `:132-138` — AC2's action half is untested: nothing asserts that `Connect` returns `Connect(<selected profile>)` or that a double-click on a row does. AC2 is not only drawing; it is the card's "connect with one click". Plausible bugs that pass today: `connect` taking the first profile instead of the selected one, a dropped `double_clicked()` branch, `Connect` enabled with nothing selected. One `press(.., "Connect")` test with two profiles, the second one selected, covers the button; a double-click is two clicks in one frame pair (or `PointerButton` events with `RawInput::time` set). (My r1 wrongly treated all of AC2 as drawing-only.)
- `src/ui/profiles.rs:205-212` (`ask_delete`) and `:165-169` — the r2 fix for the architecture finding (Delete threw away an unsaved edit) has no regression test. Plausible bugs: `ask_delete` going back to `open_form(true)` (the edit is lost again), or the `form_on_selection` guard dropped (Delete on profile B while A's form is open asks `Delete A?`). Test: Edit, change the name in `form.profile`, press Delete → the form keeps the changed name and `confirm_delete` is set; and with `New` open, `Delete` is disabled (`press` → no `confirm_delete`).



