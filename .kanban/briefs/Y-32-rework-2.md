# Y-32 — Production profiles read-only by default; reconnect at start

You implement card Y-32 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-32-*.md`. Nothing else on the
board concerns you.

## Goal
Owner picked: Production read-only by default, and reconnect at start.

## Constraints
- Default only for new profiles, in `ProfileForm` when the environment changes to Production and the profile has
  no id yet.
- `app_settings` `open_profiles` (comma-separated ids) written on exit (`on_exit` / save path the tabs already
  use) and read in `App::new`; connect via the normal `connect`, but skip a profile whose password lookup
  would prompt (use the same check the password prompt uses, without opening it).
- One attempt per profile; no retry.

## Boundaries
`src/ui/profiles.rs`, `src/ui/app.rs`, `src/ui/app/connection.rs`, `src/store/settings.rs`, `src/ui/app/view.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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




