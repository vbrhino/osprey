# Review brief Y-01 — facet: test-coverage

You review ONE facet of card Y-01. You do not fix anything; you do not commit.

## The card
## Story

As a user of an Elasticsearch or Redis without authentication, I want to save and open that profile without any password or keychain, so that it connects on every system.

## Scope

- `Auth` on profiles, store migration 7
- Authentication choice in the profile form for ES and Redis
- `Auth::None` skips the credential store on connect and on save

## Out of scope

- the credential store itself (Y-02)
- SQL Server auth modes

## Acceptance criteria

- [ ] test: an ES profile with `Auth::None` connects without calling `keychain.password` and without a prompt, also when the keychain fn returns an error
- [ ] test: migration 7 leaves existing profiles on `Auth::Password`
- [ ] kittest: choosing None in the ES form hides User and Password and saves `Auth::None`
- [ ] live ES: a profile with `Auth::None` against a server without security returns `_cat/indices` (use a test that starts from the existing live_es helpers; if the test ES requires auth, assert the 401 is shown as an auth error, not a keychain error)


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

# Y-01 review: test-coverage, round 1

`cargo test -q` passes. The ACs are covered by a test each, but with gaps in the edge cases.

Findings:

- src/ui/profiles.rs:1255 (`choosing_none_hides_user_and_password_and_saves_no_credentials`): the test never types a password, so `assert_eq!(password, None)` holds trivially. Dropping `self.password.clear()` on Save (profiles.rs:265) would still pass. A typed password would then reach the keychain via `FormAction::Save`. Type a password before choosing None; assert `password == None`.
- src/ui/app/tests/es.rs:90: connect is tested for ES only, but the card scope says "ES and Redis". The guard in `open_connection` is kind-independent, but there is no Redis connect test with `Auth::None` and a broken keychain. Add one in tests/redis.rs. It also pins that `cfg.user` is cleared (connection.rs:187), which no test asserts. Seed a user on the profile and assert it is empty in the `Connect` cfg.
- src/ui/app/connection.rs:424: the new save branch for `Auth::None` has no test. A `Auth::None` save should do three things:
  - remove the id from `session_passwords`;
  - call `delete_password` so the stale keychain entry goes (assert `stored_password(id) == None` after seeding one);
  - not error when `store_error` is set or the keychain is broken.
  Removing the branch would leave a stale password behind, and a broken keychain would show `PASSWORD_NOT_STORED` on a profile with no password. Nothing catches either.
- src/ui/app/tests/es.rs:90: the test never asserts that `keychain.password` was not called. It relies on BROKEN producing a prompt or error as a side effect. The `Auth::None` guard sits before the `session_passwords` arm, and that ordering is untested. Add a case with a session password present. The `cfg.auth == None` assertion partly covers it.
- src/ui/profiles.rs:1280 (`a_new_form_with_a_bare_url_starts_on_none`): the comment promises "one with userinfo is not", but only the bare-URL case is tested. Missing:
  - `http://user:pw@host` leaves or sets Password;
  - a host that is not http(s) leaves Password;
  - an existing profile (`id.is_some()`) is not touched;
  - `auth_picked` stops the guess.
  Any regression in `guess_auth_from_host` besides the bare-URL case goes unnoticed. This is real new behaviour with no stated AC, so add cases for it or remove the heuristic.
- src/ui/profiles.rs:187-290: the API-key mode is new, with no test:
  - `api_key` is derived from `id.is_some() && cfg.user.is_empty()`;
  - the label switches to "API key" and the User field is hidden;
  - Save clears the user.
  An edit of a stored basic-auth profile with an empty user flips to API key silently. Add one test per behaviour: the label, the hidden user, and the saved user being empty.
- src/ui/profiles.rs:258: for MSSQL, Save forces `Auth::Password`. No test pins that SQL Server forms show no Authentication row and cannot save None. Add a minimal kittest, because SQL Server auth is out of scope and must not change.
- src/store/profiles.rs:79 (`Auth::parse`): no test that an unknown label falls back to `Password` (documented as the safe default). Auth::None is round-tripped through the existing equality tests, but the fallback is not. A one-line store test is enough.
- tests/live_es.rs:191: the test passes on both outcomes by design, so it cannot fail on a regression in the connected branch. It also builds `EsConfig::from_conn` directly instead of going through a profile with `Auth::None`. It therefore proves the ES client works unauthenticated, not that `Auth::None` yields that config. This is acceptable per the AC wording, but the unit test in es.rs carries the `Auth::None` path alone. Its `ConnectFailed` message check is fine. Note the `.unwrap()` on env vars is not guarded beyond `live_server()`.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
