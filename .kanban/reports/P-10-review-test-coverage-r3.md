# P-10 review — test-coverage, round 3

Scope: fix commit 3c440af (tests only; no production code changed) against the round 2 finding. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (318 passed).

## Round 2 finding

- `src/ui/app.rs:272` `retire_run_state` drops the question: fixed. `a_database_switch_or_a_new_connection_retires_the_question_and_the_override` now opens a new question before `Disconnected` and again before `Connected`. Each step asserts `confirm.is_none()` and `no_run_sent`. Removing `self.confirm = None` fails both asserts.

## New defects from the fix

None. `no_run_sent` drains the channel and fails on any `Execute`/`Explain`. It skips catalog asks, which is right: a connection event sends catalog asks of its own (`request_databases`), not a run. The new `confirm_writes` assertions are correct: a stored `true` for `sandbox` followed by retire-to-off.

VERDICT: accept
KANBAN-DONE P-10
