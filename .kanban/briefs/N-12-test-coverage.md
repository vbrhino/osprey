# Review brief N-12 — facet: test-coverage

You review ONE facet of card N-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with client credentials, I want passwords kept in the macOS Keychain (Secret Service on Linux), so that they are encrypted by the OS and never sit in a file the app writes.

## Scope

- `src/store/secrets.rs`: `SecretError`, `set_password`, `password`, `delete_password`, one ignored round-trip test

## Out of scope

- any file storage of secrets
- a master password

## Acceptance criteria

- [ ] service `mssql-ui`, account `profile-<id>`
- [ ] `password` of a missing entry is `Ok(None)` (keyring `NoEntry`), not an error
- [ ] `delete_password` of a missing entry is `Ok(())`
- [ ] every other keyring error becomes `SecretError` with its text
- [ ] an `#[ignore]` test round-trips set → get → delete → get `None` on a throwaway id (the overseer runs it; it may prompt for Keychain access)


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

# N-12 review — test-coverage, round 1

Scope: `git diff build...HEAD` (7c46f13, `src/store/secrets.rs` only). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green; the keychain test is `#[ignore]`d and was not run here (overseer's job).

AC → test:

| AC | Test that fails if it breaks |
|---|---|
| service `mssql-ui`, account `profile-<id>` | none |
| missing entry → `password` is `Ok(None)` | ignored test, line 66 |
| `delete_password` of a missing entry is `Ok(())` | ignored test, line 67 |
| any other keyring error → `SecretError` with its text | none |
| ignored round trip set → get → delete → get `None` | present, lines 53–68 |

## Findings

- `src/store/secrets.rs:15` — no test pins the service/account names. The round trip writes and reads through the same `entry()`, so changing `SERVICE` to `"mssql_ui"` or the format to `"profile{id}"` still passes. Why it matters: that is exactly the regression that orphans every stored password after an upgrade, and it is an explicit AC. Cheap fix: in the ignored test, after `set_password`, read the item with a raw `keyring::Entry::new("mssql-ui", "profile--1")` and assert `"secret"`, using literals rather than `SERVICE` or `format!`.
- `src/store/secrets.rs:33-35`, `42-44` — no test for "every other keyring error becomes `SecretError` with its text". A broadened arm such as `Err(_) => Ok(None)` in `password` passes every test, and so does `Err(_) => Ok(())` in `delete_password`. Then a locked or denied keychain looks like "no password saved" and a failed delete looks like success, with no error. The ignored round trip cannot reach these paths. Fix without a keychain: move the two matches into pure functions over `keyring::Result<…>`, e.g. `fn found(r: keyring::Result<String>) -> Result<Option<String>, SecretError>` and `fn gone(r: keyring::Result<()>) -> Result<(), SecretError>`. Then give them plain (not ignored) unit tests: `Err(NoEntry)` → `Ok(None)` / `Ok(())`, and `Err(Error::NoStorageAccess(..))` or `Err(Error::Invalid(..))` → `Err(SecretError(text))` where `text` equals the error's `to_string()` wrapped by the `keychain: ` prefix. These run on every `cargo test`, including CI and Linux without a Secret Service.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
