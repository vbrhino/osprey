# Review brief R-01 — facet: test-coverage

You review ONE facet of card R-01. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every icon to show its real glyph, so that the gear, carets, folder and database icons are not random letters.

## Scope

- `src/ui/theme.rs`: font order in `fonts()` and its tests

## Out of scope

- the icon set itself
- any other style change

## Acceptance criteria

- [ ] `fonts()` lists `Phosphor` first in both the proportional and the monospace family, followed by Inter / JetBrains Mono
- [ ] a test that fails on the current order: for every glyph in `icons::ALL`, the first font of each family whose data covers the codepoint is Phosphor (read the cmap of the embedded font bytes, e.g. with `ab_glyph`/`skrifa` as egui uses them, or `epaint` APIs — whatever is already in the dependency tree)
- [ ] text still renders in Inter: a test lays out `"Run"` with `fonts()` and finds no replacement glyph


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
