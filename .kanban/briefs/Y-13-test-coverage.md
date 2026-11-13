# Review brief Y-13 — facet: test-coverage

You review ONE facet of card Y-13. You do not fix anything; you do not commit.

## The card
## Story

As a user searching an index, I want the match column filled for keyword fields too, so that I see where every hit matched.

## Scope

- private-use highlight markers
- marks detection follows the constants
- stray marker chars in data stripped

## Out of scope

- match column layout
- which documents match

## Acceptance criteria

- [ ] live ES: searching a keyword field value (index with a keyword field `city` = `Gent`) gives a match cell `city: Gent` with `Gent` as the marked range
- [ ] live ES: searching a text field word gives a marked range around exactly that word
- [ ] test: a cell value containing U+E000 outside the match column shows without it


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

# Y-13 review r1 — test-coverage

cargo test -q: green. Live ES tests are `#[ignore]`, not run here.

## Findings
1. src/es/reply.rs:22-26 (`asks_marks`) — only the uppercase escape `` is tested (reply.rs ~567). The raw-char branch and the lowercase `` branch have no test. The `to_ascii_lowercase` handling is the new logic of this card; dropping it, or breaking the raw-char check, leaves every test green. Add two `shape` tests: body with raw U+E000 and body with `` each give a `match` column.
2. src/es/reply.rs:430-441 (`write_value`) — stripping is tested for a top-level string `_source` value only. Strings inside arrays/objects take the `other` branch (`{other}`), which keeps U+E000/U+E001; this is neither covered nor stripped. AC "a cell value containing U+E000 outside the match column shows without it" is only half proven for nested values. Either add a test (`_source: {"tags": ["a\u{E000}"]}`) and strip, or document scalar-only scope.
3. src/es/reply.rs:539-547 (`data_cells_drop_the_match_markers`) — asserts only `_source` col 3. Does not show the stripping is not applied to the `match` column itself in the same set (a hit with both marked highlight and marker-bearing data). A stripping regression that also hits the match cell would be caught only by other tests; low risk, optional.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
