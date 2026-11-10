# P-19 implement r4

Only the two rework findings; implementation (`parse_showplan`, `rel_ops`, `node`, `object`,
`actual_rows`, `warnings`) is unchanged since r1. Tests only, one file.

## Finding 1 — RelOp nested three levels, child count per level

`src/model/plan.rs` (commit `ad887b2`):

- new fixture `CHAIN`: `Sort` → `Nested Loops` → `Clustered Index Scan`, each RelOp nested in the
  element of the operator above it (`<Sort>` / `<NestedLoops>`), subtree costs 6 / 5 / 2.
- new test `each_level_keeps_only_its_own_children`: child counts 1 / 1 / 0, the operator at each
  level, the grandchild's `object`, and `own_cost` 3.0 for the mid-level node.

Mutation check — `rel_ops` recursing into the RelOps it already collected (flattening): fails
`each_level_keeps_only_its_own_children`, `children_are_the_nearest_relop_descendants`,
`own_cost_is_the_subtree_cost_minus_the_children`. Restored after.

## Finding 2 — `StmtSimple` without `QueryPlan`, document without `StmtSimple`

`src/model/plan.rs` (commit `5268de3`): the r2 test that held both cases is split into two named
tests, each with its own case widened — no coverage removed.

- `a_statement_without_a_query_plan_is_a_plan_without_roots`: `SET NOCOUNT ON` with a
  `StatementSetOptions` child and no `QueryPlan` → one `Plan`, `total_cost` 0, `roots` empty.
- `a_document_without_statements_is_empty`: `<BatchSequence />` **and** a `Batch` with an empty
  `<Statements />` → `Ok(vec![])`.

Mutation checks — dropping planless statements fails the first test; returning `Err` when no
`StmtSimple` is found fails the second. Restored after.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `352 passed; 0 failed; 3 ignored` (15 `model::plan`),
43 integration + 2 example tests ok.

Caveat for the next round: `.cargo/config.toml` pins a shared `target-dir`
(`/Users/rhino/.cache/mssql-ui-target`) for all worktrees of this crate. A first run here reused a
test binary from a sibling worktree and reported a phantom failure
(`ui::editor::tests::typing_ends_the_hold_of_ctrl_space`, panic at `src/ui/editor.rs:1010` in a
336-line file) and 0 matching `model::plan` tests. After a forced rebuild (`touch src/model/plan.rs`)
everything is green; the failure does not exist on this branch.

## Committed

`kanban/P-19`: `ad887b2` (finding 1), `5268de3` (finding 2) — not pushed. Earlier: `880a2f7` (r1),
`c1a42b8` (r2), `a77d6d9` (r3).

## Open

- Nothing outside `src/model/plan.rs`; `Cargo.toml` untouched (`roxmltree =0.21.2` already pinned).
- Fixtures are hand-written in the real schema shape; no live server reachable from this board
  (port 1433 is a tunnel to a client's server), so they are not captured showplans.
- `DeferredCompile`, statements inside `Trigger`/`Proc` and per-statement `StatementId` are not
  modelled — P-20 needs no more than what is here.

KANBAN-DONE P-19
