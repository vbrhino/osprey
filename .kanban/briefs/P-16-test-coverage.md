# Review brief P-16 — facet: test-coverage

You review ONE facet of card P-16. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want completion while I type, Ctrl+L for a plan and F12 for a definition, so that the editor works like a database IDE.

## Scope

- `src/ui/editor.rs`: `EditorAction`, new `show`, popup, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- handling the actions (P-18, P-21)

## Acceptance criteria

- [ ] `show` returns `Run` on Ctrl+Enter / Run button, `Explain { actual: false }` on Ctrl+L, `Explain { actual: true }` on Ctrl+Shift+L, `GoToDefinition` on F12 with the identifier at the cursor
- [ ] typing a word character or Ctrl+Space opens a popup of up to 12 candidates below the cursor; Up/Down select, Tab/Enter accept (replacing the returned range), Esc closes; typing filters live; Enter with the popup open does not insert a newline
- [ ] accepting moves the cursor to the end of the inserted text
- [ ] an `Explain` button next to `Run`
- [ ] the pure parts (applying a candidate to text + cursor) are tested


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

# P-16 review — test-coverage, round 3

Scope: `git diff build...HEAD` (ae45b6d, 94fe01f, 140cf70). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (466 passed).

Round-2 finding addressed:
- `typing_ends_the_hold_of_ctrl_space` covers it.
- In a scratch copy, the round-2 mutant (drop `&& !typed_something`, `src/ui/editor.rs:169`) now fails that test at `editor.rs:1010`.
- All acceptance criteria and the edge cases from earlier rounds have a test that fails if the behaviour breaks.

## Findings

None.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
