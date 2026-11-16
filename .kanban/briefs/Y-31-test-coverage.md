# Review brief Y-31 — facet: test-coverage

You review ONE facet of card Y-31. You do not fix anything; you do not commit.

## The card
## Story

As a user writing SQL all day, I want to set the editor's font size, line numbers, line wrapping and tab width, so that the editor fits how I work.

## Scope

- `Preferences` ▸ `Editor`: `Font size` Small/Normal/Big (independent of Text size), `Line numbers`, `Wrap lines`, `Tab width` 2/4/8

## Out of scope

- fonts other than the bundled monospace
- per-tab settings

## Acceptance criteria

- [ ] kittest: line numbers on draws a gutter with 1..n aligned to the lines, also when lines wrap (number only on the first visual row); off draws none
- [ ] kittest: wrap off makes a long line scroll horizontally; on wraps it at the editor width
- [ ] test: Tab with width 2 inserts two spaces (and snippet Tab still expands a snippet first)
- [ ] test: Big makes the editor font larger without changing the grid or tree text
- [ ] settings round-trip and survive a restart; syntax colouring and bracket matching still work (existing editor tests pass)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
