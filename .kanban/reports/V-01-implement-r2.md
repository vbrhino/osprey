# V-01 implement — round 2

Commit: `345c6dc` — live tests for the three test-coverage findings. No production code changed.

## Changed
- `tests/live.rs`
  - `a_result_of_exactly_the_allowance_ends_without_a_pause`: allowance 1000, `TOP 1000` → `QueryDone { total_rows: 1000 }`, no `Paused` (catches a pause after the last allowed row).
  - `the_allowance_counts_the_rows_of_every_set_and_batch_of_the_run`: allowance 1000, `TOP 400; TOP 400; GO; TOP 400` → chunks `(0,400) (1,400) (2,200)` then `Paused { rows: 1000 }`; lifted → `QueryDone { total_rows: 1200 }` (catches a per-set or per-batch counter).
  - `the_plan_of_an_actual_run_does_not_count_against_the_allowance`: actual plan, allowance 5, `TOP 5` → `started, rows, plan, done`, `total_rows: 5` (catches plan XML rows counted or paused on).

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib 1441 passed, all suites ok).
- Live (127.0.0.1:14330): `cargo test --test live -- --ignored --test-threads=1 allowance` — 4 passed (the 3 new + round-1 pause/resume). The full live suite passed in round 1 (101/101); production code is unchanged since.

## Open
- Architecture review note (taste, accepted): `WorkerHandle` duplicates the shape of `engine::Handle<C>` plus `allowance`. Kept as is: architecture.md specifies `WorkerHandle` as its own struct, and the allowance belongs to SQL only.

KANBAN-DONE V-01
