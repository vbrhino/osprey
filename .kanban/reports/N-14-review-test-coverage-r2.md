# N-14 review — test-coverage, round 2

Delta checked: `591d384..5bf9780` (test-only change in `src/store/favorites.rs`).

## Round-1 finding

- `src/store/favorites.rs:137` `unstarring_removes_only_the_one_table` — **fixed**. Fixture now stars `other.example.test/master.dbo.Orders` and expects it to survive. Mutation check (scratch copy, DELETE `WHERE server_name = ?` replaced by `WHERE ? IS NOT NULL`): this test fails at `favorites.rs:161`; the other 4 pass. No new defect: the existing three-column cases are kept and the assertion message is accurate.

## Findings

None.

## Note (environment, not this card)

`CARGO_TARGET_DIR=~/.cache/mssql-ui-target` is shared across worktrees. With it, `cargo test` in this worktree ran a stale build: `store::favorites::tests` was missing from `--list`, yet the suite reported green. Verified here with an isolated target dir: clippy clean, `store::favorites` 5/5 pass. Workers' and reviewers' "tests green" in this worktree cannot be trusted until that is fixed (e.g. per-worktree target dir).

VERDICT: accept
KANBAN-DONE N-14
