# Review brief Y-03 — facet: test-coverage

You review ONE facet of card Y-03. You do not fix anything; you do not commit.

## The card
## Story

As a user whose password is not stored, I want Enter or a Connect button in the password prompt to connect, so that I can open the profile.

## Scope

- root cause of the lost Enter fixed
- Connect and Cancel buttons
- no key handler acts while a modal is open
- a wrong typed password is not kept for the session

## Out of scope

- the credential store (Y-02)
- profile form changes (Y-04)

## Acceptance criteria

- [ ] kittest: typing a password in the prompt and pressing Enter yields a connect with that password (through the App, not only the prompt type)
- [ ] kittest: clicking Connect does the same; Cancel and Esc close the prompt without connecting
- [ ] kittest: Enter while the prompt is open does not also trigger the tree or editor action it would trigger without the modal
- [ ] test: after an authentication failure the session password of that profile is gone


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

# Y-03 review r2 — test-coverage

Tests: `cargo test --lib tests::connection` → 40 passed.

## r1 findings

| r1 finding | Status |
|---|---|
| Enter test does not fail on the restored root-cause bug (unconditional `request_focus()`); WSL comment misleading | **Not fixed** — test and comment unchanged (src/ui/app/tests/connection.rs, `enter_in_the_password_prompt_connects_with_the_typed_password`). Either make it fail on the old code or drop the regression claim from the comment. |
| Criterion 3: plain Enter vs. tree action not tested | **Not fixed** — only `ctrl_enter_in_the_password_prompt_does_not_run_the_editor_behind_it` (editor). No test with a focused/selected tree row and Enter asserting no extra `Command::Connect`. |
| cancel/esc combined, Cancel lacked `session_passwords` assert | Fixed — split into two tests, both assert prompt closed, no session password, no connect. |
| No test for hold/release helpers | Fixed — `keys_are_held_only_while_a_modal_is_open_and_handed_back` covers pass-through and hold+return. |

No new defects from the fixes.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
