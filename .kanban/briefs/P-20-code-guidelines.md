# Review brief P-20 — facet: code-guidelines

You review ONE facet of card P-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a readable plan tree with the expensive operators standing out, so that I see at a glance what to fix.

## Scope

- `src/ui/plan_view.rs`: `show_plan`, `cost_share`, tests

## Out of scope

- a graphical plan diagram (later)

## Acceptance criteria

- [ ] `cost_share` = own_cost / total, clamped to 0..=1; total 0 → 0
- [ ] `show_plan`: the statement (first line, hover full), then a collapsing tree, all open; each node: op (logical in weak text when it differs), object, `est rows` / `actual rows` (actual in red when > 10× or < 0.1× the estimate), a cost bar with %; nodes ≥ 25% in bold; warnings as ⚠ with text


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
