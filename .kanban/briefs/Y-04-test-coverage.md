# Review brief Y-04 — facet: test-coverage

You review ONE facet of card Y-04. You do not fix anything; you do not commit.

## The card
## Story

As a user creating or editing a connection, I want to test it before saving, so that I know the details are right.

## Scope

- Test connection button in the profile form
- off-thread single connection test per engine
- result line with version and time or the error

## Out of scope

- changing how saved profiles connect
- credential store changes

## Acceptance criteria

- [ ] live SQL: Test connection with the test server's details shows 'Connected:' and the SQL Server version, nothing saved to the store
- [ ] live SQL: a wrong password shows the login error, the form stays open with its values
- [ ] live Redis and live ES: Test connection shows the server version
- [ ] kittest: editing a field after a result clears it; closing the form while a test runs does not crash or show a stale result later
- [ ] test: with an empty password field on a saved profile the stored password is used; with Auth::None no credential store call is made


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

# Y-04 review — test-coverage (r1)

Ran: fmt, clippy -D warnings clean; `cargo test --lib` 1515 pass (4 new kittests present). Live tests not run (need servers).

## Findings

1. src/ui/app/connection.rs `start_test` (new) — typed-password-wins branch `(Some(typed), _)` untested. The only password test uses an empty field. Bug "stored password always used, typed ignored" (the point of testing a changed password) passes all tests. Add: saved profile + stored pw + typed pw → stub sees AUTH with typed.
2. src/ui/app/connection.rs `stored_password` Err paths (`Lookup::Ask`, `Lookup::Locked` → `fail_test`) untested. Nothing proves a locked/unavailable store shows `NO_STORED_PASSWORD`/`LOCKED_VAULT` instead of testing with an empty password or hanging. `BROKEN` is already available as a seed.
3. src/ui/app/connection.rs `(None, None) => Ok(String::new())` untested: a new (unsaved) profile with empty password must not touch the store. A new-profile kittest would pin it.
4. src/ui/profiles.rs `prepared(false)` / `validate(.., named)` — pure helpers, no unit test. "A test needs no name" (nameless form still tests) and "Save still demands a name" are not asserted; swapping `named` flags or dropping the check breaks Save/Test with no failing test. Same for the refactor of Save into `prepared(true)`: Auth::None clearing user/password, API-key user clear, and ES userinfo split (`split_userinfo` host/user/secret reaching the test request) have no test through the new path. Test-time validation errors (`Test::Shown(Err)` on bad host/port) also unasserted.
5. src/ui/app/tests/test_connection.rs — AC "nothing saved to the store" has no test. Nothing asserts the profile list / credential store is unchanged after a test click (e.g. no new profile, no password written, form still open). A test that saved would pass.
6. AC "wrong password shows the login error, the form stays open with its values" — only covered by the ignored live SQL test, which calls `test_connection` directly and does not exercise the form. No kittest for a failing test (stub that errors, e.g. `-ERR`/WRONGPASS or closed port): error line shown, `profile_form.is_some()`, fields intact. The error rendering branch (`Test::Shown(Err)`) and the `Err` poll path are untested.
7. src/ui/app/tests/test_connection.rs:`editing_a_field_clears_the_shown_result` — only toggles one checkbox. `fields()` compares profile/password/database/api_key; a regression dropping `password`, `database` or `api_key` from the tuple still passes. Cheap to add a typed-text case (password or host).
8. src/ui/app/tests/test_connection.rs:`closing_the_form_while_a_test_runs_drops_its_result` — weak on "stale": the new form is a fresh `ProfileForm` whose `test` is `Idle`, so it passes even if the answer were retained anywhere harmless. Also the last `query_by_label_contains("error")` is label-fragile. It does catch a panic/hang on send. Acceptable; strengthen by asserting a *second* test on the reopened form shows its own result, not the old one.
9. `Test connection` disabled while `Running` (`add_enabled(!running…)`) untested: double-click spawning two threads/two connections not caught. Assert the stub saw exactly one connection/PING after clicking twice.
10. src/es/worker.rs `version_text` / `test_connect` formatting (OpenSearch vs Elasticsearch, missing `number`, empty/missing `cluster_name` → no suffix) and src/conn/probe.rs `Connected: {server}, {n} ms` — pure formatting with no offline test; only ignored live tests (ES live test also silently returns when no server). Unit test `version_text` on JSON bodies (pure, no network). `version_text` was extracted from `server_version`, so existing ES tests may cover the Elasticsearch case indirectly, but not OpenSearch/cluster suffix.
11. tests/live_redis.rs `test_connection_shows_the_version` — does not run `test_connect`'s PING failure path; fine. Redis wrong-password not required by AC. No finding beyond noting live Redis/ES assert only prefix (`starts_with("Connected: Redis ")` accepts any version) — acceptable per AC "shows the server version".

## Severity
Defects in this facet: 1, 2, 5, 6 (AC-bearing behaviour with no failing test); 4, 7, 9 are real gaps in changed logic. 3, 8, 10 minor.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
