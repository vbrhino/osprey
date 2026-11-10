# Review brief Q-03 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
