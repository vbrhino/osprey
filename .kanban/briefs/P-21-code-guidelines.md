# Review brief P-21 — facet: code-guidelines

You review ONE facet of card P-21. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Ctrl+L to show the estimated plan and Ctrl+Shift+L to run with the actual plan, so that tuning is one keystroke.

## Scope

- `src/ui/app.rs`: Explain actions, plan results, tests

## Out of scope

- comparing plans (deferred)

## Acceptance criteria

- [ ] `Explain` actions go through the same run gate as runs (actual plans can write); estimated plans skip the confirm dialogs
- [ ] `Plan` events parse with `parse_showplan`; the results area gets a `Plan` tab next to the result tabs (selected when a plan arrives); a parse error shows in the status
- [ ] the plan shows with `show_plan`, one per statement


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
