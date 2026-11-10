# P-06 — implement r1

Branch `kanban/P-06`, commit `c3bd28b` — "P-06: Worker: estimated and actual execution plans".

## Changed

### `src/db/worker.rs`

- `Command::Explain` is implemented; the placeholder is gone. `Execute` and `Explain` both go through
  one new `query()`: clear the cancel flag, take the connection out of its slot, gate, run, then
  report context / reconnect after a cancel. `Execute` computes `guarded` as
  `read_only && !allow_write`, `Explain` as `read_only` (no override for a plan request).
- New private `Plans { None, Estimated, Actual }`:
  - `request()` — the `SET … ON` / `SET … OFF` pair (`SHOWPLAN_XML` estimated, `STATISTICS XML`
    actual), `None` for a plain run.
  - `runs()` — false only for `Estimated`: the read-only gate is not asked about a script the server
    never executes; its batches still go inside the backstop transaction.
- `execute()` gained `plans` (the execute path is reused, not copied):
  `BEGIN TRANSACTION` → `SET … ON` as a batch of its own → the batches → `SET … OFF` →
  `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION`. The OFF comes **before** the rollback: with
  `SHOWPLAN_XML` on, the server answers a batch with a plan instead of running it, so a rollback sent
  first would never roll back. The OFF runs on every path (also after a failing batch, and after a
  script that never ran), except a cancel, whose connection and settings are already gone. A failing
  `SET … ON` sets `failed`, so no batch of the script is sent — an estimated plan that could not be
  asked for never runs the script.
- `Event::Plan { query_id, xml }` is sent before `QueryDone`/`QueryFailed` whenever anything was
  collected; `QueryDone { total_rows }` never counts plan XML as rows.
- `run_batch()` collects a set whose only column is `Microsoft SQL Server 2005 XML Showplan`
  (`is_plan_set`) into `xml` instead of streaming it: no `ResultStarted`, no `set_index` consumed, no
  row counted. Everything else streams as before.
- Cancel works unchanged for `Explain`: `wait_for` polls the flag, `Ended::Cancelled` hands the
  dropped connection to `reconnect_after_cancel`.
- Plumbing: `events`, `notify` and `cancel` are now one `Uplink { events, notify, cancel }` (Copy)
  passed to `handle`, `query`, `execute`, `run_batch`, `report_context`, `reconnect_after_cancel`;
  the free `send` is `Uplink::send`. Required: adding `plans`/`xml` pushed three functions past
  clippy's `too_many_arguments` (7), and `#[allow(..)]` is not allowed. No behaviour change.
- Tests: the placeholder test `explain_answers_its_own_query_while_plans_are_not_implemented` is
  replaced by `explain_without_a_connection_answers_its_own_query`. The cancel-flag-clear test for
  `Execute` now covers `Explain` too — both commands share `query()`, so a second test would test the
  same line.

### `tests/live.rs`

Helpers `send_plan`, `run_plan`, `plan_xml`; `sequence()` renders a `Plan` event as `plan` (it
formatted the whole XML document before). Six live tests, all `#[ignore]`:

| test | criterion |
|---|---|
| `an_estimated_plan_is_plan_xml_and_opens_no_result_set` | one XML with `<ShowPlanXML`, `QueryDone { total_rows: 0 }`, no set; `SELECT 1` afterwards streams rows (showplan off again) |
| `an_estimated_plan_on_a_read_only_connection_is_not_refused_and_writes_nothing` | no gate for an estimated plan; `SELECT … INTO #planned` really did not run (`OBJECT_ID` NULL); `@@TRANCOUNT` back to 1, so its backstop closed |
| `an_actual_plan_streams_its_rows_and_adds_one_plan` | 5 rows in set 0 + one plan, `total_rows: 5`; the run afterwards carries no plan |
| `an_actual_plan_on_a_read_only_connection_is_refused_before_it_runs` | gate stands for an actual plan; nothing reached the server |
| `a_plan_with_a_failing_batch_still_turns_its_request_off` | OFF after a failing batch; the plan of the batch that came back is still sent; the next run streams rows |
| `cancelling_a_plan_reopens_the_connection_it_cancelled` | cancel of an actual plan → `QueryFailed { "cancelled" }`, connection reopened, next run normal |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings; unit `306 passed; 0 failed; 3 ignored`; live suite compiles,
`36 ignored` (not run — the brief forbids it, and nothing here touched port 1433); doc tests and
examples pass.

## Decisions where the criteria were silent

- A query that failed still sends the `Plan` event with the plans of the batches that did come back
  (locked by `a_plan_with_a_failing_batch_still_turns_its_request_off`).
- A failing `SET STATISTICS XML ON` is treated like a failing `SET SHOWPLAN_XML ON`: the query fails
  and no batch runs. Only the estimated case is in the criteria.
- The plan-set rule is the column name, so a plain `Execute` whose own script sets `STATISTICS XML`
  on also gets those sets collected into `Plan` instead of into the grid.
- A plan set consumes no `set_index`, so the grid's set numbers stay consecutive.

## Left open

- The six live tests are **unrun** (per the brief). Two assumptions in them need the overseer's run:
  the actual plan's XML set arrives after the statement's row set, and `SET SHOWPLAN_XML ON` is
  accepted inside the backstop transaction.
- Nothing in the UI sends `Explain` yet — P-21; parsing and showing the XML is P-19/P-20.
- `Command::Definition` and `LoadCatalog` are still placeholders (P-08).

KANBAN-DONE P-06
