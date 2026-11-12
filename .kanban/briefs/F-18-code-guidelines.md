# Review brief F-18 — facet: code-guidelines

You review ONE facet of card F-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want keywords, strings and comments coloured, so that scripts are readable.

## Scope

- SQL via the existing lexer, redis-cli lines, console request lines + JSON bodies; only visible lines laid out; colours from `ui::theme`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [ ] a multi-line comment colours correctly when its start is off-screen (tested)
- [ ] matching bracket highlighted


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
