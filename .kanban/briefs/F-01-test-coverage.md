# Review brief F-01 — facet: test-coverage

You review ONE facet of card F-01. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want named diagnostic queries one keystroke away, so that I see activity and blocking without writing DMV queries.

## Scope

- `src/diag/` (header parser, bundled list via `include_str!`, user dir loader)
- `diagnostics/mssql/activity.sql`, `diagnostics/mssql/blocking.sql`
- palette entries `Diagnostics: <title>` for the active engine

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] header parsed (title, engine, needs, delta-key); a test runs `Kind::check_read_only` on every bundled script and fails on any that is refused
- [ ] choosing `Diagnostics: Activity` opens a tab bound to the active profile titled `Activity` and runs it; on a read-only profile it runs without override
- [ ] activity: session, login, host, program, database, status, command, wait type, wait ms, blocked by, CPU, reads, open tx, statement text, `is_me` (from `sys.dm_exec_sessions`, `sys.dm_exec_requests`, `sys.dm_exec_sql_text`); a `WAITFOR DELAY` in a second session appears (live test on 14330)
- [ ] blocking: head blockers first, waiters indented in a `chain` column (recursive CTE over `blocking_session_id`, sleeping head blockers via `sys.dm_exec_input_buffer`); live test with a held `UPDATE` in a second session
- [ ] a permission error shows `needs <needs>` from the header; a user `.sql` in `<data dir>/diagnostics/mssql/` appears without restart


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
