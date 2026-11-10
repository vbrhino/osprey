# Review brief P-19 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-19 review — test-coverage, round 1

Ran `cargo test -q model::plan`: 10 passed.

Findings:

1. src/model/plan.rs:63-76 (tests 157-367) — no fixture has a RelOp nested three levels deep (both fixtures: root + leaves only). A `rel_ops` that does not stop at a `RelOp` (flattens all descendants) makes `join.children` contain grandchildren too; every test would still pass, since all children are leaves. "children = the nearest RelOp descendants" is only half tested (wrapper element skipped, nearest-stop not). Add root → child (with its own child) → grandchild, assert child counts per level. It also makes `own_cost` meaningful for a mid-level node.
2. src/model/plan.rs:128-135 — warnings: only one warning, only on the root. Not covered: several warnings in order (`PlanAffectingConvert` carries attributes and sits next to others), a warning on a child that must not show on its parent, an empty `<Warnings />`. A `descendants()` bug or a dropped second warning goes unnoticed.
3. src/model/plan.rs:96-105 — `object`: only "no Index" is tested. Missing leading/middle part (no `Database`), an `Object` with no known attributes → `None`, and the "first `Object` child" rule (two `Object` children) are untested. The criterion says "absent parts left out"; only the trailing absent part is covered.
4. src/model/plan.rs:109-125 — `actual_rows`: single-thread and two-thread cases are covered. Not covered: `RunTimeInformation` present with a counter lacking `ActualRows` (→ 0 / `Some(0)`), and a `RunTimeInformation` without counters (→ `None`). Edge behaviour is implemented but unpinned.
5. src/model/plan.rs:47-59 — no test for a `StmtSimple` without `QueryPlan`/`RelOp` (`roots` empty, still one `Plan`), nor for a well-formed document without any `StmtSimple` (→ `Ok(vec![])`). Both are real server outputs (e.g. SET/DECLARE statements) and the `Ok`/`Err` boundary is part of the criterion.
6. src/model/plan.rs:162, 206 — fixtures are hand-written and trimmed, not captured showplans ("real showplan fixtures"): no `QueryPlan` siblings such as `MemoryGrantInfo`/`OptimizerHardwareDependentProperties`, no `OutputList` with `ColumnReference` children. Low weight, but the nested-`RelOp`-inside-other-elements shape (finding 1) is where real plans differ.
7. src/model/plan.rs:342-360 — prefixed-namespace test asserts only `statement` and `physical_op`; the prefixed path through `object`, `warnings`, `actual_rows` is unchecked. Low weight (shared `has_tag_name` path).

Tests that catch no plausible bug: none; each one maps to a criterion.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
