# Review brief Y-32 — facet: test-coverage

You review ONE facet of card Y-32. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want new Production profiles read-only unless I say otherwise, and the connections I had open to come back when I start Osprey, so that I am safe by default and back at work at once.

## Scope

- profile form: choosing `Production` for a NEW profile ticks `Read only` (the user can untick it); an existing profile is never changed
- `Preferences` ▸ `Reconnect at start` (default on): at exit the ids of open connections are saved; at start those whose password is stored (or need none) reconnect, the rest stay closed without a prompt

## Out of scope

- forcing read-only on Production
- reconnecting profiles whose password is not stored

## Acceptance criteria

- [ ] kittest: a new profile switched to `Production` shows `Read only` ticked; unticking it and saving keeps it off; editing an existing Production profile that is writable leaves it writable
- [ ] app test: with two connections open at exit, a new App on the same store reconnects both (one connect each) when their passwords are in the vault; a profile without a stored password is not connected and no password prompt opens
- [ ] app test: with `Reconnect at start` off, nothing connects at start
- [ ] app test: a reconnect that fails at start shows its error under the profile like a manual connect, and is not retried (Windows/NTLM lockout rule)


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

# Y-32 review — test-coverage (r1)

Ran: reconnect tests (9 pass), `a_new_profile_switched_to_production…` (pass).

## Findings

1. src/ui/app/tests/readonly_default.rs:~135 (`edit_form` + last assertion) — "an existing profile is never changed" is not tested. The edit case opens a saved Production/writable profile and never changes the Environment, so `environment != environment_before` is false. Deleting the `self.profile.id.is_none()` guard in src/ui/profiles.rs:~266 leaves the test green. Needed: edit a saved writable non-prod profile, switch it to prod, assert Read only stays unticked. Real gap against the card's core rule.

2. src/ui/app/tests/reconnect.rs — "or need none" branch (`Auth::None` skips the password check, src/ui/app/connection.rs `needs_password`) has no test. The `profile()` helper always uses `Auth::Password`. If the check is dropped, or inverted so that Auth::None profiles never reconnect, no test fails. Add a profile with `Auth::None`, no stored password, and assert it connects once.

3. src/ui/app/tests/reconnect.rs — id in `open_profiles` with no saved profile (deleted since exit) is skipped via `let … else continue`. Untested; a panic or an abort of the loop there would block every later reconnect. One extra id in the open list covers it.

4. src/ui/app/tests/readonly_default.rs — the single test chains four behaviours (default tick, environment tick, untick+save, edit) so the first failed assert hides the rest, and the "unticked after prod saves unticked" path relies on field indexes (2, 4, 6) that break on any form reorder. Minor; split if finding 1 is fixed.

5. src/ui/app/tests/reconnect.rs `a_reconnect_that_fails…` — the "not retried" half only checks that no new worker appeared after one extra `drain_events`. It would not catch a retry triggered on a later frame/update. Weak, but acceptable given the code has no retry path. Optional: run an `app.update`-style step before the final assert.

## Covered
- store round trip of `open_profiles` and `reconnect_at_start` (incl. unreadable text) — good.
- Start submenu writes the setting — good.
- reconnect_at_start off; two reconnect with one connect each; no prompt and no thread for the no-password profile — good.
- on_exit writes only the still-open ids — good.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
