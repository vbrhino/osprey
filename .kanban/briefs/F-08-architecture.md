# Review brief F-08 — facet: architecture

You review ONE facet of card F-08. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want warnings and bad estimates marked on the plan, so that the cause of a slow query stands out.

## Scope

- warnings `PlanAffectingConvert`, `SpillToTempDb`, `NoJoinPredicate`, `ColumnsWithNoStatistics`, `MemoryGrantWarning` per operator; skew `RunTimeInformation @ActualRows` vs `@EstimateRows` ≥ 10× on actual plans

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a fixture plan for `WHERE varchar_col = N'x'` shows the conversion warning; a list panel names each warning and selects its operator on click
- [ ] skew is flagged only on actual plans
- [ ] live: an actual plan on 14330 with an implicit conversion shows the badge


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-08 review — architecture (r1)

Scope held: only `src/model/plan.rs`, `src/ui/plan_view.rs`, `tests/live.rs`. No new public items; `show_plan`/`cost_share`/`parse_showplan` signatures unchanged. No Cargo/lib/mod edits. fmt, clippy `-D warnings`, `cargo test -q` green. No threading concerns (pure UI/parse code).

Findings:
- src/ui/plan_view.rs:~150 (`show_node`) — `response.response.scroll_to_me(None)` runs every frame while an operator is selected — the user cannot scroll away from the selected operator in the enclosing scroll area; the view snaps back until another selection is made. Scroll only on the frame the list entry was clicked (e.g. return the click and scroll once, or clear a "pending scroll" flag in the temp data).
- src/ui/plan_view.rs:~32 — selection key is `("plan-selection", plan.statement)`: two statements with identical text in one batch share a selection. Minor; key on the plan's position instead if cheap. Not a blocker.
- src/model/plan.rs:~113 — plan-level warnings (`PlanAffectingConvert`, `MemoryGrantWarning`, `ColumnsWithNoStatistics`) are attached to the first root; the list then names the first operator for them, which is imprecise but the only operator-less home without a new field (architecture fixes `Plan`'s shape). Acceptable; documented in the doc comment.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
