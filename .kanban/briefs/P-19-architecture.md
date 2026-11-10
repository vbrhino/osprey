# Review brief P-19 — facet: architecture

You review ONE facet of card P-19. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the server's showplan XML as a tree of operators with rows and costs, so that a plan can be read in the app.

## Scope

- `src/model/plan.rs`: `PlanNode`, `Plan`, `parse_showplan`, tests with real showplan fixtures

## Out of scope

- drawing (P-20)

## Acceptance criteria

- [ ] one `Plan` per `StmtSimple`: `statement` = `StatementText`, `total_cost` = `StatementSubTreeCost`
- [ ] a `RelOp` becomes a node: `PhysicalOp`, `LogicalOp`, `EstimateRows`, `EstimatedTotalSubtreeCost`; `own_cost` = subtree cost minus the children's subtree costs (never below 0); children = the nearest `RelOp` descendants
- [ ] `object` from the first `Object` child (`[Database].[Schema].[Table].[Index]`, absent parts left out)
- [ ] actual plans: `actual_rows` = sum of `ActualRows` over `RunTimeCountersPerThread`
- [ ] `Warnings` children become strings (element names, e.g. `NoJoinPredicate`, `PlanAffectingConvert`)
- [ ] the namespace `http://schemas.microsoft.com/sqlserver/2004/07/showplan` is matched by local name; invalid XML → `Err`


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

# P-19 review — architecture (round 1)

Checked: `git diff build...HEAD` (only `src/model/plan.rs`, +366), `.kanban/architecture.md` lines 534-543 and 155/176, `Cargo.toml`, fmt/clippy/tests.

- Scope: one file changed; no `Cargo.toml`, `lib.rs` or `mod.rs` edits. `roxmltree =0.21.2` and `pub mod plan;` were already in place.
- Signatures: `PlanNode`, `Plan` and `parse_showplan` match the architecture field for field, with the same derives (`Clone, Debug, PartialEq`).
- Threading: pure, synchronous function; no channels, threads or shared state. The UI and DB thread rules are untouched.
- Over-engineering: none. Private helpers are small and each is used; no traits or generics. The `OBJECT_PARTS` const is justified.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q plan` (11 passed) are clean.

Findings: none.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
