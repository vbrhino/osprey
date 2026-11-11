# F-01 review — test-coverage, round 1

Scope: `git diff build...HEAD`. `cargo test -q`: all green (live tests ignored, not run).

## Findings

- `src/diag/mod.rs:79` (`load`) — no test that the palette lists only the active engine's scripts; this gap hides a real bug. `BUNDLED` is not keyed by engine. `load(Kind::Redis, None)` parses the mssql scripts with marker `#`. Their first line `-- title: …` ends the header at once, so the `engine:` line is never read. `parse` then returns `Some` with title `activity` / `blocking`. Result: a Redis or Elastic tab's palette lists `Diagnostics: activity` and `Diagnostics: blocking`, and choosing one sends T-SQL to Redis/ES. The AC requires "palette entries … for the active engine". Needed: a test that `load(Kind::Redis, None)` and `load(Kind::Elastic, None)` return nothing. Ideally also an app-level test that Ctrl+P on a Redis tab lists no `Diagnostics:` row. Both fail today.
- `tests/live.rs` `activity_lists_a_waiting_session_and_marks_its_own` — only `session`, `wait_type`, `command`, `statement_text` and `is_me` are checked. Many AC columns are never named: login, host, program, database, status, wait ms, blocked by, CPU, reads, open tx. `value()` panics only for a column the test asks for, so dropping or renaming any of these passes. Fix: assert the full column-name list of the result.
- `src/ui/app.rs:826` / `src/ui/app/tests/diag.rs` — "appears without restart" is tested only at `diag::load`. Nothing checks that the palette reloads its titles on every Ctrl+P. If `set_diagnostics` moved to startup or first open, every test still passes. Fix: an app test that opens the palette, drops a script into the user dir, reopens it and finds the new row. This needs the user dir to be injectable (see next finding).
- `src/ui/app/diag.rs:17,29` — the app tests read the developer's real `<data dir>/diagnostics` through `diag::user_dir()`. They are not hermetic: a local user script whose title matches `diag activ` and sorts first, or a broken one, changes or breaks `choosing_activity_…`. Making the dir injectable fixes this and the previous finding.
- `src/diag/mod.rs:22` — only code 300 is tested. A typo in 297 or 229 goes unnoticed, and the permission message then loses its `needs …` prefix. Fix: one assertion per code, e.g. a table-driven case in `only_a_permission_error_names_what_the_script_needs`.
- `src/diag/mod.rs:44` — the documented fallback "a missing title is the file name" is never tested. Every fixture has a `title:` line. A user script without a header would then show under an empty or wrong title, and nothing fails.

## Covered adequately

- check_read_only on every bundled script
- header field parsing, including the body/`needs:` decoy
- engine-mismatch exclusion
- palette → tab title, profile, `allow_write=false`, no confirm on a read-only profile
- the `needs` prefix, end to end through `drain_events`
- the blocking chain: indentation, sleeping head first with input-buffer text, `blocked_by`

VERDICT: rework
KANBAN-DONE F-01
