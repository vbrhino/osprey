# T-03 review — code-guidelines (r1)

fmt, clippy `-D warnings` clean; `uat_report` example test passes. No `#[allow]`, no dead code.

Findings:
- tests/uat/support.rs:`impl Drop for Uat` → `log_line` — `log_line` uses `expect`; if it fails while the thread is already panicking (the failed-scenario path this Drop exists for), a second panic aborts the process and hides the original failure. Why it matters: a failing run is exactly when the log must not take the test binary down. Low likelihood (disk error only); optional: ignore the write error in Drop.
- examples/uat_report.rs:`parse` — `Scenario { name, steps: Vec::new(), passed: None }` is built twice and the `position` / `unwrap_or_else` / `scenarios[index]` dance is more involved than needed. Why it matters: taste-level; a small `Scenario::new(name)` would remove the duplication. Not blocking.
- examples/uat_report.rs:`parse` last branch — `if let … else if let …` chain; a `match` on `(passed, step, file)` would read flatter. Taste, not blocking.

VERDICT: accept

KANBAN-DONE T-03
