# Review brief N-17 — facet: test-coverage

You review ONE facet of card N-17. You do not fix anything; you do not commit.

## The card
## Story

As a user with credentials for several clients and environments, I want a connection manager that groups my profiles by folder (e.g. `Acerta/DICCO`) and environment, colours each environment, and edits a profile with a password field and a read-only switch, so that I connect with one click and see at once how careful I must be.

## Scope

- `src/ui/profiles.rs`: `ProfileAction`, `ProfileManager`, `grouped`, `environment_color`, tests

## Out of scope

- storing (the app calls the store and the keychain)
- import/export
- test connection button (later)

## Acceptance criteria

- [ ] `grouped` returns folders sorted, each with its profiles by environment then name; an empty folder name sorts first as `(no folder)`
- [ ] list: per folder a collapsing header; per profile a row `name · env label` with a coloured env chip and a `RO` mark when read-only; double-click or `Connect` → `Connect(profile)`
- [ ] `New` opens an empty form with `read_only` **on**, environment `Local`, port 1433, host empty, `trust_cert` and `encrypt` on
- [ ] `Edit` opens the selected profile; the password field is empty and means `keep the stored password`; typing one → `Save { password: Some(..) }`, else `password: None`
- [ ] `Save` validates with `crate::ui::connect::validate` plus a non-empty name; a failure shows in red and returns nothing
- [ ] `Delete` asks a confirmation in the form (`Delete <name>?` Yes/No) before returning `Delete(id)`
- [ ] `environment_color`: Production red, Acceptance orange, Test yellow, Dev green, Local grey; distinct from each other
- [ ] `set_error` shows a message (e.g. a keychain or connect failure) under the list


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-17 review — test-coverage (r2)

Scope: `git diff build...HEAD` (`b5a039e`, `66df61b`), `src/ui/profiles.rs`. `cargo fmt --check` clean, clippy clean, `cargo test --lib profiles` 19 passed.

r1 findings resolved: AC3 defaults (exact `Profile` equality), AC4 password `None`/`Some` + empty on Edit, AC5 blank name and `connect::validate` delegation, AC6 Yes/No gate, no-action-per-frame. Each new test fails on the bug its comment names; the `press` helper panics when a label is not drawn, so a disabled or missing button cannot pass silently.

## Findings

- `src/ui/profiles.rs:174-178` and `:132-138` — AC2's action half is untested: nothing asserts that `Connect` returns `Connect(<selected profile>)` or that a double-click on a row does. AC2 is not only drawing; it is the card's "connect with one click". Plausible bugs that pass today: `connect` taking the first profile instead of the selected one, a dropped `double_clicked()` branch, `Connect` enabled with nothing selected. One `press(.., "Connect")` test with two profiles, the second one selected, covers the button; a double-click is two clicks in one frame pair (or `PointerButton` events with `RawInput::time` set). (My r1 wrongly treated all of AC2 as drawing-only.)
- `src/ui/profiles.rs:205-212` (`ask_delete`) and `:165-169` — the r2 fix for the architecture finding (Delete threw away an unsaved edit) has no regression test. Plausible bugs: `ask_delete` going back to `open_form(true)` (the edit is lost again), or the `form_on_selection` guard dropped (Delete on profile B while A's form is open asks `Delete A?`). Test: Edit, change the name in `form.profile`, press Delete → the form keeps the changed name and `confirm_delete` is set; and with `New` open, `Delete` is disabled (`press` → no `confirm_delete`).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
