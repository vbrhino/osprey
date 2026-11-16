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

KANBAN-DONE Y-32
