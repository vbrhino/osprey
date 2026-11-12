# T-03 report (round 3)

## Changed
- `tests/uat/support.rs`:
  - `Uat` carries its output dir; `start` = private `start_in(uat_dir(), ..)`. Screenshots and step log go under that dir.
  - Truncation once per log path (`STARTED_LOGS`), replacing the global `Once`, so a test can use its own temp dir without touching `target/uat/steps.jsonl`.
  - New test `a_scenario_logs_its_start_and_whether_it_panicked`: builds a passing `Uat` and a panicking one (`catch_unwind`) in a temp dir, asserts the exact logged lines (`scenario`/`start`/`passed` keys, `passed` true vs false).
  - New test `a_run_empties_the_log_once`: stale log is emptied, second line does not truncate the first.
- Mutation check: inverting `!panicking()` fails the first test; removing the truncation fails the second.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (uat crate 3 passed, 11 ignored; all others ok).

## Open
- Key round-trip is checked against the keys `parse` reads (asserted literally), not by calling `parse` itself: the reader lives in the example binary.

KANBAN-DONE T-03
