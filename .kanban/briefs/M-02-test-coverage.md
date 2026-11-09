# Review brief M-02 — facet: test-coverage

You review ONE facet of card M-02. You do not fix anything; you do not commit.

## The card
## Story

As a user running a script, I want `GO` lines to separate batches the way SSMS does, so that scripts with several batches run as written.

## Scope

- `src/sql/batch.rs`: `split_batches` and its tests

## Out of scope

- `GO <count>` repetition
- any other file

## Acceptance criteria

- [ ] `"SELECT 1\nGO\nSELECT 2"` → `["SELECT 1", "SELECT 2"]`
- [ ] `go`, `Go` and `  GO  ` (alone on a line, any case, surrounding whitespace) split; `GOTO x` and `SELECT 1 GO` do not
- [ ] a `GO` line inside a multi-line '…' string (including one with an escaped `''`), a multi-line /* */ comment, or a multi-line [..] identifier does not split
- [ ] `\r\n` line endings split the same as `\n`, and no `\r` remains in the batches
- [ ] batches are trimmed; empty or whitespace-only batches (e.g. a trailing GO, `GO\nGO`) are dropped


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

# M-02 review — test-coverage r1

Method: `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (9 tests). Mutation-tested `batch.rs` standalone (copy in scratchpad, no project files touched).

| Mutation | Result |
|---|---|
| drop `\r\n` handling | all 9 pass ✗ |
| drop `--` line-comment state | all 9 pass ✗ |
| drop `]]` escape in brackets | all 9 pass ✗ |
| drop `line_start == Normal` check | 3 fail ✓ |
| drop `''` escape | all pass. Not a gap: toggling on each `'` gives the same state at line ends |

## Findings

- `src/sql/batch.rs:192` `crlf_splits_like_lf_and_leaves_no_cr`: can't fail. The AC "no `\r` remains in the batches" is untested. With CRLF handling removed, `"GO\r"` still trims to `GO` and the trailing `\r` of each single-line batch is trimmed away. Fix: use a multi-line batch, e.g. `"SELECT 1\r\nFROM t\r\nGO\r\nSELECT 2"` → `["SELECT 1\nFROM t", "SELECT 2"]`. I checked that this probe fails on the mutant.
- `src/sql/batch.rs:185` `go_after_a_line_comment_still_splits`: only catches a line comment that fails to reset at the newline. Nothing tests that a line comment hides a quote, bracket or `/*`. With the `--` state deleted, the suite stays green, but `SELECT 1 -- don't\nGO\nSELECT 2` would stop splitting, because the apostrophe opens a string. That is a real, common script shape. Fix: put a `'` (or `[`/`/*`) in the comment text of this test.
- `src/sql/batch.rs:179` `go_in_a_bracket_identifier_does_not_split`: nothing tests the escaped `]]` inside `[..]`, so deleting that branch goes unnoticed. The string test checks the analogous `''` escape, so the omission is inconsistent. `[a]]\nGO\nb]` would split wrongly if the escape broke. Fix: add `]]` to the bracket test.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
