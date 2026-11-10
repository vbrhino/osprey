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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
