# Review brief Q-03 — facet: test-coverage

You review ONE facet of card Q-03. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every icon to render, so that I see stars, pins and arrows instead of empty boxes.

## Scope

- string literals in `src/ui/**/*.rs` that use a symbol glyph

## Out of scope

- any layout or behaviour change
- text characters `…`, `—`, `·`, `→`, `×` in prose, accented letters, test data strings

## Acceptance criteria

- [ ] no UI string in `src/ui` (outside tests and comments) contains `★ ☆ ▦ ▤ 📌 ⚠ ▶ ✓ ƒ ▾`; each became the matching `icons::` const (★ STAR, ☆ STAR, ▦ TABLE, ▤ LIST, 📌 PUSH_PIN, ⚠ WARNING, ▶ PLAY, ✓ CHECK, ƒ FUNCTION, ▾ CARET_DOWN)
- [ ] the close mark of tabs uses `icons::X`, Export and Copy buttons show `icons::EXPORT` / `icons::COPY` before their label
- [ ] existing tests that compared a glyph string compare against the icon const instead; the test count is unchanged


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
