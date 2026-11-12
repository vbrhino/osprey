# F-15 review — architecture, round 2

Checked `git diff c41c3e4..HEAD` (1a9e487). fmt, clippy `-D warnings` and `cargo test -q` are green.

## Round 1 findings

- **OFF skipped after a failed batch** — fixed. The statistics `SET` now runs in the worker as `Plans::Statistics` (`worker.rs:944`) through the same on/off request as the plan modes, so OFF is sent after a failed batch and skipped only for cancel or lost connection, as for plans. `collects()` is narrowed to `Estimated | Actual` (`worker.rs:957`), so no plan is collected for statistics. `runs()` stays true for it, so the script runs.
- **UI splicing SQL and `if/else if` chain** — fixed. `with_statistics` and the `GO` wrapping are gone. `run.rs` passes `statistics` through `Backend::execute` and `Command::Execute`, and the Elastic branch is back to its original two-way form.
- **`Collected` and the 1 MiB cap** — optional in round 1; unchanged, acceptable.
- **Messages tab for any info message** — acceptable scope growth; unchanged.

## New defects from the fix

None. The new `statistics` field on `Command::Execute` and `Backend::execute` is minimal, and all call sites are updated. The toggle is drawn only for MSSQL (`view.rs`). The Kv backend ignores the flag.

VERDICT: accept

KANBAN-DONE F-15
