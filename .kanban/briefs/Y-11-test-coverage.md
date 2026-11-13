# Review brief Y-11 — facet: test-coverage

You review ONE facet of card Y-11. You do not fix anything; you do not commit.

## The card
## Story

As a user whose profiles have no stored password, I want to save a typed password from the prompt, so that each connection asks only once.

## Scope

- Save in <store> checkbox in the prompt
- write after a successful connect only
- locked vault unlocked once per session

## Out of scope

- store choice dialog
- vault format

## Acceptance criteria

- [ ] kittest: vault store, profile without stored password: type password with Save checked, connect succeeds (live SQL), close and reopen the connection: no prompt; the vault holds the password
- [ ] kittest: a failed connect with Save checked writes nothing to the store
- [ ] kittest: with Save unchecked the password is kept for the session only (reopen: no prompt; new App with the same vault: prompt)
- [ ] kittest: store 'This session only' shows no checkbox
- [ ] kittest: opening three profiles in a row after one vault unlock never shows the unlock modal again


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

# Y-11 review — test-coverage (r1)

`cargo test -q` passes.

Findings:

- src/ui/password_prompt.rs:84-87 (tests in src/ui/app/tests/passwords.rs:517-590) — no test drives checkbox → `PromptAction::Connect(_, save)`. Every save test calls `answer_password(PromptAction::Connect(.., save))` directly. A bug such as `save` not wired into the action, `save` defaulting to false, or the `store.is_some() && save` guard being dropped would pass all tests. Only the checked state of the rendered box is asserted (`toggled`, line ~571). Add one kittest: type a password, press Connect with the box left checked, assert `save_when_open` holds the id. Add one with the box clicked off, assert it does not.
- src/ui/app/tests/passwords.rs:544-562 — the "unchecked" case never goes through the UI (same cause as above), so the "Save unchecked" criterion is covered only at the `answer_password` level.
- src/ui/app/passwords.rs:205-209 / src/ui/app/connection.rs:238-248 — saving to a locked vault (`write_password` → `ask_unlock(AfterUnlock::Save)`) after connect is untested. `vault_app` always unlocks first. Scope says "locked vault unlocked once per session"; a regression there (the unlock modal re-asking, or the save lost after unlock) is not caught.
- src/ui/app/passwords.rs:186-192 (`save_offer`) — only Vault and Session are tested. The `Os` → "OS keychain" branch and a keychain write failure are untested. The `Err` → `profile_error` path in `save_typed_password` is also untested.
- src/ui/app/tests/passwords.rs:578-590 (`three_profiles_in_a_row_unlock_the_vault_once`) — weak. It only checks that `secrets.unlock` stays `None` after `Connect`. It never reaches a connect or a prompt, so it would not catch a modal reappearing through the prompt or save path. It overlaps existing unlock tests.
- Acceptance criterion 1 asks for "live SQL"; the tests fake `Event::Connected`. The risk is that the real connect path never reaches `save_typed_password`. The event handler at events.rs:229 is covered by the fake event, so this is acceptable only if the live-SQL criterion is verified elsewhere.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
