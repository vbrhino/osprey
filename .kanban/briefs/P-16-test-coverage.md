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

# P-16 review — test-coverage, round 2

Scope: `git diff build...HEAD` (ae45b6d + 94fe01f). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (465 passed).
Probes and the mutant below were run in a scratch copy, not in the worktree.

All seven round-1 findings are addressed:
- The fix for the popup staying open is guarded by `typing_a_space_closes_the_popup` and `a_character_that_ends_the_word_closes_the_popup`.
- `apply_candidate` has direct unit tests.
- `probe_range` is gone.
- The Up key, the stronger position test, Shift+Enter, and Explain with a selection or on blank text are now tested.

## Findings

1. `src/ui/editor.rs:169` (`held = … && !typed_something`) — no test kills the mutant that drops `&& !typed_something`. With that mutant all 35 editor tests pass, and the round-1 bug comes back through Ctrl+Space:
   - Ctrl+Space on `SELECT * FROM `, then type a space, then Enter → `"SELECT * FROM  [orders]"`.
   - The real code gives `"SELECT * FROM  \n"`, which is correct.

   Why it matters: the new `held` state is exactly what keeps an empty-word popup up. The tests only cover "Ctrl+Space keeps it up" (`ctrl_space_opens_the_popup_on_an_empty_word`) and never "typing ends the hold". The two existing close-on-typing tests open the popup by typing, so `held` is false there.

   Add a test: Ctrl+Space on an empty word, type a space, assert the popup is gone and that Enter writes `\n`.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
