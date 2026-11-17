# Review brief Y-41 — facet: code-guidelines

You review ONE facet of card Y-41. You do not fix anything; you do not commit.

## The card
## Story

As a user opening a Redis key, I want a body that fits its type, so that a ranking reads as a ranking and a single string reads as a value.

## Scope

- string: no grid; `value_view` fills the body
- hash: `field | value` grid + value pane (as Y-40)
- list: `index | value` (index weak), head to tail, + value pane
- set: `member` with the tree filter box narrowing it via `SSCAN MATCH` on the server
- zset: `# | member | score` with a score bar relative to the page's highest score
- stream: the timeline of Y-42 (until then: the paged grid)
- column headers in Dutch/English as the rest of the app (`field`, `value`, `member`, `score`, `index`)

## Out of scope

- stream groups (Y-42)
- folder table (Y-43)
- writing

## Acceptance criteria

- [ ] kittest: `shop:config:feature:dark` shows `on` as a value, no grid header
- [ ] kittest: `shop:leaderboard` shows `Klant 12` first with score 980 and a full bar, `Klant 48` with 512 and a bar of about half
- [ ] kittest: `shop:cart:7` shows indexes 0..2 weak and `BK-001` first
- [ ] live: a set of 5 000 members with filter `sess-a*` shows only matching members, fetched with `SSCAN … MATCH sess-a*`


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
