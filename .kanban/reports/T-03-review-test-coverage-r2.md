# T-03 review — test-coverage (round 2)

Run: `cargo test --example uat_report` 4 pass; `cargo test --test uat` 1 pass (new `relative` test), 11 ignored.

Fixed from round 1:
- passed scenario, several scenarios plus summary count, no-result scenario, zero-step failed scenario: `every_scenario_is_listed_with_its_own_result`, `a_failed_scenario_ends_on_its_last_shot` (exactly one `shot last`).
- dark ground and offline: `the_page_is_dark_offline_and_escaped`.
- bundled test split into four named tests.
- `relative` (relative image paths): `a_screenshot_is_logged_relative_to_the_uat_directory`.
- stale-scenario truncation: `LOG_STARTED` empties the log once per run; the code is correct, but see below.

Still open:
- tests/uat/support.rs:~468 — `Drop for Uat` has no test. The pass/fail write via `!std::thread::panicking()` is the writer half of AC2 ("a failed scenario is marked failed"). Inverting it, or dropping the `passed` line, leaves every test green, because the parser tests use hand-written logs. Also no round-trip test proves the writer's keys (`scenario`, `start`, `step`, `file`, `passed`) match what `parse` reads. The ignored UAT scenarios are the only place a `Uat` is built; a test that builds one inside `catch_unwind` (panicking vs. not) and reads the log would cover both gaps.
- tests/uat/support.rs:~131 — the `LOG_STARTED` truncation has no test; removing it passes all tests. Lower severity, covered only manually.

VERDICT: rework

KANBAN-DONE T-03
