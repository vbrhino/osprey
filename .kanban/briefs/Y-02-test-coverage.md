# Review brief Y-02 — facet: test-coverage

You review ONE facet of card Y-02. You do not fix anything; you do not commit.

## The card
## Story

As a user on WSL or another system without a usable OS keychain, I want Osprey to store my passwords in an encrypted vault I unlock once per session, chosen in a welcome dialog, so that my passwords are kept safely without a keychain.

## Scope

- `secret_store` setting: os / vault / session
- encrypted vault file (Argon2id + XChaCha20-Poly1305)
- welcome dialog on first start and in Settings
- unlock modal, reset, change master password
- moving passwords when switching store

## Out of scope

- profile and connection behaviour beyond asking the chosen store
- syncing the vault between machines

## Acceptance criteria

- [ ] test: a vault written with master password A opens with A and returns every password; with B it fails with 'wrong master password' and leaves the file unchanged
- [ ] test: two writes of the same map produce different ciphertexts (fresh nonce) and the file never holds a password in plain text (grep the bytes)
- [ ] test: a write that fails halfway (temp dir made read-only before rename) leaves the previous vault readable
- [ ] test: switching os -> vault moves every profile password and deletes them from the old store only after all writes succeed; a failing write leaves the old store complete
- [ ] kittest: first start without `secret_store` shows the welcome dialog; with the OS probe failing, `vault` is preselected
- [ ] kittest: connecting a password profile with `vault` and a locked vault shows the unlock modal; Cancel stops the connect
- [ ] no password, master password or key appears in any `Debug` output (test the Debug of the vault and settings types)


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

# Y-02 review — test-coverage, round 1

Scope: `git diff build...HEAD` (2c296da, 13f1b81). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (1494 + suites).

AC 1–3 (vault master A/B, fresh nonce + no plaintext, torn write) and AC 6 (locked vault → unlock modal, Cancel stops) have tests that fail on the bug they name. Gaps:

## Findings

1. `src/ui/unlock.rs:276` — Debug AC: `Welcome::new(...)` is built with an empty `master`/`repeat`, so a derived `Debug` on `Welcome` (which holds the typed master password, `welcome.rs:50-51`) would still pass the test. Type `master-secret` into `welcome.master`/`welcome.repeat` before formatting. This is the one dialog that takes a new master password on first start.

2. `src/ui/app/tests/passwords.rs:49` — kittest AC "first start shows the welcome dialog": the test builds the app with `App::with_worker` and calls `welcome_if_unchosen()` itself. The only production call is `App::start` (`src/ui/app.rs:410`). Delete that line and every test stays green, so the first-start dialog is never shown. Build through `App::with_env`, or a test seam that runs `start`. Add a negative case: a store with `secret_store` set, or an in-memory store (`Store::dir` is None), shows no dialog.

3. `src/ui/app/passwords.rs:256` — first start for an existing user (`secret_store` unset, keychain works, profiles saved) treats the keychain as `from` and moves its passwords. This is the upgrade path. Untested: if `from` ends up `None`, those users silently lose every saved password when they pick vault or session. Test: OS probe OK, `seed_password`, `answer_welcome(Choose(Vault, master))`, then check the password is in the vault and gone from the keychain.

4. `src/ui/app/passwords.rs:174-183, 315-326` — `erase_on_unlock` has no test. A profile deleted or switched to `Auth::None` while the vault is locked should lose its vault entry on unlock. If the queue is dropped or never drained, the password of a deleted profile stays in the vault forever. Test: locked vault holding `profile_account(id)`, `erase_password(id)`, `answer_unlock(Unlock(master))`, then check the entry is gone.

5. `src/ui/app/passwords.rs:160-163, 333-337` — no test covers saving a password while the vault is locked (`AfterUnlock::Save`). If the deferred write is lost, the profile form reports success (`Ok(())`) but the password is not stored. Test: save a password profile with a locked vault, unlock, then check `vault.password(..)`.

6. `src/ui/app/passwords.rs:281-294` — "reset" is a scope item with no test at any level. A reset that leaves `secrets.vault` populated, or leaves `erase_on_unlock` set, writes to a deleted file or erases the wrong entries in the next vault. One that does not switch the modal to create mode asks for a master password that no longer exists. Test: `answer_unlock(Reset)` → file gone, `secrets.vault` None, `unlock` in create mode, `VAULT_RESET` shown.

7. `src/ui/app/passwords.rs:347-371` — "change master password" is tested only at `Vault::change_master`. `answer_change_master` is untested: a wrong current password should keep the modal open with the error, and a right one should replace `secrets.vault` with the re-keyed vault. If the old `Vault` stays in memory after the change, the next write uses the old salt/key and the new master password no longer opens the file. Assert `Vault::unlock(path, new)` still works after a following `write_password`.

8. `src/ui/app/passwords.rs:128-131, 156-159, 442, 498-503` — the `session` store has no test at all: no read path (prompt with `SESSION_ONLY`), no write into `session_passwords`, no switch to or from it. It is one of the three AC'd settings values. Minimum: switching `os → session` keeps nothing in the keychain only after the session map holds every password, and `read_password` under `Session` asks.

9. `src/ui/app/passwords.rs:257-260, 338-341` — leaving a locked vault (`vault → os` from the welcome dialog) goes through `ask_unlock(Switch)` and then `switch_store` after unlock. Untested: if the switch is dropped after unlock, the store choice is lost; if it runs before unlock, `collect` fails with "the vault is locked".

10. `src/store/settings.rs:112` / `src/store/vault.rs:116-117` — minor edge cases: an unknown stored `secret_store` text reads as None, and passes/lanes of 0 or above 16 are `NotAVault`. Neither is tested; only the memory bound is. Cheap one-line additions to the existing tests.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
