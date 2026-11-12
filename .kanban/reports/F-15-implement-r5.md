# F-15 implement r5

Round 2 steer: merged `build` (T-13).

## Changed
- Merge commit of `build`; one conflict in `src/ui/app/run.rs` (`start_run`) resolved keeping both sides: `record` only when not `refresh` (build), plus `let statistics = self.io_time;` (F-15).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1366 unit tests passed, all suites ok).

## Open
Nothing.

KANBAN-DONE F-15
