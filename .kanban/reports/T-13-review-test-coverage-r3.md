# T-13 review — test-coverage r3

Checked `b4f7503` (merge of `build`; diff `ff45e2f..HEAD`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` pass (lib 1321 passed; live 85 ignored without `MSSQL_TEST_*`). Live tests not run by this reviewer. The implementer reports 85/85 live passed on 14330, sequentially.

## r2 findings

- None in r2. Nothing to re-check.

## Merge delta

- `vendor/tiberius`: unchanged since r2. The patch and the vendor `--stat` are the same.
- `tests/live.rs`: the merge only adds lines. No T-13 test was dropped:
  - `stream_items` (`tests/live.rs:3590`) and its tests are still there.
  - `a_procedure_reports_each_count_once` (`tests/live.rs:3674`) is still there.
  - Build's new live tests come after them.
- `src/db/worker.rs:1240`: still ignores `Info`, `RowCount` and `Error`. The merge's auto-resolved changes (`Handle`/`Uplink` move, `ReadSchema`) do not touch the item match.
- No new defect found.

## Findings

None.

VERDICT: accept

KANBAN-DONE T-13
