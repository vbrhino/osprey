# Review brief A-17 — facet: test-coverage

You review ONE facet of card A-17. You do not fix anything; you do not commit.

## The card
## Story

As a user confirming a write, I want to see every write in the script, so that I confirm what really runs.

## Scope

- the confirm dialog shows the full script scrollable, or a list of every refused statement with line numbers, plus batch and statement counts

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: a script with writes on lines 3 and 40 lists both
- [ ] the counts are shown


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

# A-17 review — test-coverage (r1)

Ran `cargo test -q`: 16 passed.

- src/ui/run_gate.rs:~395 (`dialog_shows_the_whole_script_and_its_counts`) — AC1 (writes on lines 3 and 40 both visible) is covered: UPDATE on line 3, DELETE on line 40, both asserted in the drawn text; would fail on a re-introduced line cut. OK.
- src/ui/run_gate.rs:~99 `counts` / `plural` — only the plural branch ("41 lines, 2 batches") is asserted. The singular branch (`1 line, 1 batch`) and the `es` vs `s` rule are untested; a bug such as "1 lines" or "2 batchs" in the singular/zero path passes. Add a pure-helper test (`counts("SELECT 1") == "1 line, 1 batch"`). The helpers are pure, so the UI exemption does not apply.
- src/ui/run_gate.rs:~99 `counts` — batch count comes from `split_batches`, which expands `GO n` repeats (and drops `GO 0`). No test pins whether the shown count means "batches in the text" or "batches that run". A `GO 3` script would show 3 batches for 1 block; behaviour unasserted either way.
- Same test asserts the 41-line / 2-batch string only via an exact match on one label; fine, but the dialog has no test that the counts label sits beside the script for the non-Write kinds (`Override`). Minor.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
