# Review brief Q-05 — facet: test-coverage

You review ONE facet of card Q-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to pick the kind (SQL Server, Redis) and the pill colour of a profile in its form, so that each connection is recognisable at a glance.

## Scope

- `src/ui/profiles.rs`: `environment_color` palette, `profile_color`, `ProfileForm`, `FormAction`
- the existing `ProfileManager` uses `ProfileForm` for its edit form

## Out of scope

- the connections tree (Q-16) and removing the manager window (Q-17)
- connecting to Redis (Q-23)

## Acceptance criteria

- [ ] `environment_color`: local `#8a8f98`, dev `#3fb950`, tst `#e3b341`, acc `#f0883e`, prod `#f85149`
- [ ] `profile_color` returns the profile's colour when set, else the environment colour (tested both ways)
- [ ] the form has a Kind selector (SQL Server / Redis); switching kind on a new profile changes a port still at the other kind's default (1433 ↔ 6379) and leaves a typed port alone (tested on the pure helper behind it)
- [ ] the form has a colour picker with a `Default` button that clears the colour; the pill preview next to it shows the result
- [ ] for Redis the labels read `Database index` and `User (ACL, optional)`; `Trust certificate` and `Encrypt` stay (they mean TLS)
- [ ] Save validates as before; for Redis a database that is not empty or a number 0–15 is refused with a message (tested)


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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
