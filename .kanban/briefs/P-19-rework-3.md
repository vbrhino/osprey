# P-19 — Parse showplan XML into a plan tree

You implement card P-19 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-19-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/model/plan.rs` as in `.kanban/architecture.md`, with `roxmltree`.

## Constraints
- Fixtures: write two small showplan XML strings by hand in the tests (one estimated with a join of two
  scans and a warning, one actual with `RunTimeCountersPerThread` on two threads). Keep them minimal but
  in the real schema shape.

## Boundaries
Only `src/model/plan.rs`.

## Acceptance criteria
- [ ] one `Plan` per `StmtSimple`: `statement` = `StatementText`, `total_cost` = `StatementSubTreeCost`
- [ ] a `RelOp` becomes a node: `PhysicalOp`, `LogicalOp`, `EstimateRows`, `EstimatedTotalSubtreeCost`; `own_cost` = subtree cost minus the children's subtree costs (never below 0); children = the nearest `RelOp` descendants
- [ ] `object` from the first `Object` child (`[Database].[Schema].[Table].[Index]`, absent parts left out)
- [ ] actual plans: `actual_rows` = sum of `ActualRows` over `RunTimeCountersPerThread`
- [ ] `Warnings` children become strings (element names, e.g. `NoJoinPredicate`, `PlanAffectingConvert`)
- [ ] the namespace `http://schemas.microsoft.com/sqlserver/2004/07/showplan` is matched by local name; invalid XML → `Err`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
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




