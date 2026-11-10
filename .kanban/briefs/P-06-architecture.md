# Review brief P-06 — facet: architecture

You review ONE facet of card P-06. You do not fix anything; you do not commit.

## The card
## Story

As a user tuning a query, I want its estimated plan without running it and its actual plan when I run it, so that I see where the cost goes.

## Scope

- `src/db/worker.rs`: `Explain`
- `tests/live.rs`: live tests

## Out of scope

- parsing and showing plans (P-19, P-20)

## Acceptance criteria

- [ ] estimated (`actual: false`): `SET SHOWPLAN_XML ON` alone, then each batch, collecting the single XML cell of each result, then `SET SHOWPLAN_XML OFF` on every path (also after a failing batch); `Plan { xml }` then `QueryDone { total_rows: 0 }`
- [ ] if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`
- [ ] estimated on a read-only connection: no gate (nothing executes), but inside the backstop transaction
- [ ] actual (`actual: true`): gate and backstop as for `Execute`; `SET STATISTICS XML ON` before, `OFF` after on every path; result sets stream as usual except a set whose only column is `Microsoft SQL Server 2005 XML Showplan`, which is collected into `Plan` instead
- [ ] the cancel flag works for `Explain` as for `Execute`
- [ ] live: estimated plan of `SELECT * FROM sys.objects` is one XML containing `<ShowPlanXML`; actual plan of `SELECT TOP 5 name FROM sys.objects` returns 5 rows and one plan; after either, `SELECT 1` returns rows normally (showplan is off again)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
