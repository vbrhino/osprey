# Review brief U-05 — facet: architecture

You review ONE facet of card U-05. You do not fix anything; you do not commit.

## The card
## Story

As a user with a huge script open, I want typing to stay instant, so that a big file does not make the editor sluggish.

## Scope

- `src/ui/editor.rs` / highlighting: on a keystroke, re-lex and lay out only what changed or what is visible; reuse the cached galley/rows for the rest

## Out of scope

- other editor features

## Acceptance criteria

- [ ] `editor_type_50k` in `examples/perf_frames.rs` p95 ≤ 16 ms (today 79 ms)
- [ ] `editor_type_5k` and `editor_scroll_50k` stay within budget
- [ ] highlighting stays correct after an edit that opens or closes a block comment (test)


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
