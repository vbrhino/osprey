# Review brief A-10 — facet: test-coverage

You review ONE facet of card A-10. You do not fix anything; you do not commit.

## The card
## Story

As a user who pasted `https://user:pass@host`, I want the password moved to the keychain, so that it is not stored or shown in plain text.

## Scope

- on save, userinfo of an http(s) host moves to user + keychain; the host is stored without it; `server_name` never contains `@`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test with `http://u:p@h:9200`: saved host `http://h:9200`, user `u`, password in keychain
- [ ] test: the DbKey server_name has no `@`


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

# A-10 review: test-coverage (r1)

Ran `cargo test -q`: no failures. Both ACs have a test that fails if the behaviour breaks.

- AC1 (`http://u:p@h:9200` → host `http://h:9200`, user `u`, password): `src/ui/profiles.rs:929` asserts host, user and the password in `FormAction::Save`. The password goes to the keychain through the `Save` action, as before.
- AC2 (server_name has no `@`): `src/es/protocol.rs:192` asserts `EsConfig::from_conn(..).base_url`. `src/es/worker.rs:144` sets `server_name` from `base_url`, so this covers it indirectly. No test builds the `DbKey` itself.

Findings (none block the ACs):

- src/ui/profiles.rs:929 — `split_userinfo` has one test, covering `user:pass` with no path, no uppercase scheme and a typed user field that was empty. A regression in any of these would not fail:
  - `user@host` with no password: `secret` is `None` and the password typed in the form must survive. Dropping the `if let Some(secret)` guard would wipe it.
  - Userinfo password versus a password already typed in the form: which one wins is untested.
  - A `@` in the password (`rsplit_once`): `u:p@ss@h` must give password `p@ss`. Switching to `split_once` would leak part of the password into the host.
  - A path after the host (`http://u:p@h:9200/es/`): the path must be kept.
  - `HTTP://` and `https://`: the scheme match is case-insensitive.
  - Surrounding whitespace in the host.
  - Add a small table-driven unit test on `split_userinfo` for these.
- src/ui/profiles.rs:225 — `kind == Kind::Elastic` is untested. A SQL Server host that contains `@`, or any non-Elastic profile, must pass through unchanged. Removing the kind guard would not fail any test. Add one case with a non-Elastic kind and a host with `@`.
- src/es/protocol.rs:192 — `without_userinfo` is tested only with `user:pass@` plus a path. Missing: `@` in the password (`rsplit_once`), `user@` with no password, and an `@` in the path or query (for example `http://h:9200/a@b`), where it must not be stripped because the `rest.find('/')` boundary protects it. A path `@` bug would not fail anything. Add 2–3 asserts to the existing test or a sibling.
- src/es/protocol.rs:192 — `base_url` is the only thing asserted. AC2 names the DbKey. If someone changes `worker.rs:144` to use another field, no test fails. Optional: assert the `DbKey.server_name` in a worker test with a userinfo host (`src/es/worker.rs` tests around lines 627 and 753 build configs).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
