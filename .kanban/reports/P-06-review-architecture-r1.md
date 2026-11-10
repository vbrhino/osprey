# P-06 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs`, as assigned. No
public signature changed (`Command::Explain`, `Event::Plan`, `WorkerHandle`, `spawn` as in
`architecture.md`). Channels stay `std::sync::mpsc`; the only shared state is still the cancel
`AtomicBool`, cleared at the start of `Explain` as of `Execute`. `cargo fmt --check` and
`cargo clippy --all-targets -D warnings` clean.

## Findings

1. `src/db/worker.rs:221-247` + `:255-264` (`Explain { actual: false }` on a read-only connection skips
   `check_read_only`) — a script can switch the plan request off itself and then run ungated:
   ```
   SET SHOWPLAN_XML OFF
   GO
   KILL 53            -- or DBCC …, EXEC xp_cmdshell …, SHUTDOWN, sequence/identity burns
   ```
   Batch 1 is a `SET`, which the server executes even under `SHOWPLAN_XML ON`; batch 2 then really runs.
   The backstop transaction only undoes transactional writes. The premise "nothing executes, so no gate"
   (architecture.md §Execution plans) does not hold for a script that turns showplan off, so the
   read-only guarantee ("enforced on the DB thread, every path") breaks on the estimated path. Why it
   matters: read-only is the app's core safety contract (default on for new profiles). Minimal fix,
   fail-closed like the gate: on a guarded estimated plan, refuse a script in which any batch sets
   `SHOWPLAN_XML`/`SHOWPLAN_ALL`/`SHOWPLAN_TEXT` (or simply any `SHOWPLAN` token) with
   `QueryFailed { "read-only connection: …" }` before anything is sent; plus one unit test on that
   check and one live test. The overseer may prefer to amend architecture.md instead; either way it
   needs a decision, not silence.

2. `src/db/worker.rs:716` / `:780` (`is_plan_set` applies to every query, also `Plans::None`) — a plain
   `Execute` whose script itself sets `STATISTICS XML ON` now gets those sets as `Event::Plan` instead of
   grid sets. The card scopes the rule to `actual: true`; for `Execute` it is a silent behaviour change
   of an existing command. Low impact (`ui/session.rs:111` ignores `Plan`, so those sets vanish from the
   grid until P-21 routes them). Either gate it on `plans` being `Actual`, or record the rule in
   architecture.md so P-21 knows `Plan` may arrive for an `Execute`.

3. `src/db/worker.rs:636-641` — an estimated plan whose script yields no plan rows (e.g. only
   `DECLARE`/`SET` batches) sends no `Plan`, only `QueryDone`. The criterion says `Plan { xml }` then
   `QueryDone`. Fine if intended; then say so in the docstring of `Event::Plan` consumers (P-21), since the
   plan pane must not wait for a `Plan` that never comes. Not blocking.

No over-engineering finding: `Uplink` and `Plans` are private, keep `execute`/`run_batch` under clippy's
argument limit, and replace three threaded parameters; the `query` extraction removes the duplication
`Explain` would otherwise have copied from `Execute`.

VERDICT: rework

KANBAN-DONE P-06
