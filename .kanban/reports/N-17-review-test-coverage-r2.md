# N-17 review — test-coverage (r2)

Scope: `git diff build...HEAD` (`b5a039e`, `66df61b`), `src/ui/profiles.rs`. `cargo fmt --check` clean, clippy clean, `cargo test --lib profiles` 19 passed.

r1 findings resolved: AC3 defaults (exact `Profile` equality), AC4 password `None`/`Some` + empty on Edit, AC5 blank name and `connect::validate` delegation, AC6 Yes/No gate, no-action-per-frame. Each new test fails on the bug its comment names; the `press` helper panics when a label is not drawn, so a disabled or missing button cannot pass silently.

## Findings

- `src/ui/profiles.rs:174-178` and `:132-138` — AC2's action half is untested: nothing asserts that `Connect` returns `Connect(<selected profile>)` or that a double-click on a row does. AC2 is not only drawing; it is the card's "connect with one click". Plausible bugs that pass today: `connect` taking the first profile instead of the selected one, a dropped `double_clicked()` branch, `Connect` enabled with nothing selected. One `press(.., "Connect")` test with two profiles, the second one selected, covers the button; a double-click is two clicks in one frame pair (or `PointerButton` events with `RawInput::time` set). (My r1 wrongly treated all of AC2 as drawing-only.)
- `src/ui/profiles.rs:205-212` (`ask_delete`) and `:165-169` — the r2 fix for the architecture finding (Delete threw away an unsaved edit) has no regression test. Plausible bugs: `ask_delete` going back to `open_form(true)` (the edit is lost again), or the `form_on_selection` guard dropped (Delete on profile B while A's form is open asks `Delete A?`). Test: Edit, change the name in `form.profile`, press Delete → the form keeps the changed name and `confirm_delete` is set; and with `New` open, `Delete` is disabled (`press` → no `confirm_delete`).

VERDICT: rework
KANBAN-DONE N-17
