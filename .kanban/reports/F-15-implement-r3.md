# F-15 implement r3 (rework after reviews r1)

## Changed
- Statistics SET moved from UI text-splicing to the worker: `Command::Execute.statistics`, `Backend::execute(.., statistics)`, `Plans::Statistics` in `src/db/worker.rs`. ON before the batches, OFF after them, also after a failed batch (same path as the plan request). Script text is sent untouched; `with_statistics` removed.
- `Tab.statistics: Option<StatsSummary>` parsed once in `file_messages`, not per frame; `show_messages` takes it.
- `counter` in `src/sql/statistics.rs` no longer allocates.
- Tests: `tests/messages.rs` (flag per toggle, script untouched, raw lines kept on English, tab absent without messages, rerun clears, other query dropped), parser test for summed times / missing counters, live test `statistics_run_reports_messages_and_leaves_no_setting_behind` (passes on 14330).
- Non-MSSQL guard dropped: kv/es backends ignore the flag, so no SET can reach them.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Live test green.

## Open
- `gate.rs` assertion stays weakened: the editor bar now draws the IO/Time toggle for the SQL link the test harness has.
- 1 MiB message cap (`Collected`) kept; untested.
- `Event::Messages`, `Execute.statistics`, parser not in `architecture.md`.

KANBAN-DONE F-15
