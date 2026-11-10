# Review brief P-19 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-19 review: code-guidelines (r1)

Checked: `git diff build...HEAD` (src/model/plan.rs only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean. No `#[allow]`, no dead code, no needless clones. The brief has no Standards section, so I judged against idiomatic Rust only.

Findings (taste only, none blocking):

- src/model/plan.rs:~99 `actual_rows` collects the counters into a `Vec` just to test emptiness. A single iterator with a `fold` or `Option` accumulator avoids the allocation. Cold path; optional.
- src/model/plan.rs:~64 `rel_ops` allocates a `Vec` per recursion level, and `node` re-collects it. An iterator or an accumulator parameter would avoid that. Plan sizes are small; optional.
- src/model/plan.rs:~110 `warnings` and `actual_rows` repeat the `is_element()` check that `has_tag_name` already implies. Redundant, harmless.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
