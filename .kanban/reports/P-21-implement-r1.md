# P-21 — implement report (r1)

Branch `kanban/P-21`, commit `436d806` — "P-21: App: Explain and the plan tab". Not pushed.

## Changed

| File | What |
|---|---|
| `src/ui/app.rs` | `EditorAction::Explain` routed to `App::explain`; `Event::Plan` routed in `drain_events` (only for the current `query_id`); new `show_plans` (parses every showplan document with `parse_showplan`, one `Plan` per statement, parse failure → `plan_error`); new private `ResultsTab` (`Set(usize)` / `Plan`), `Asked` (`Run` / `ActualPlan`) and `Question { dialog, asked }`; fields `selected_set` → `tab`, plus `plans`, `plan_error` |
| `src/ui/app/run.rs` | `explain(sql, actual)`: estimated plan goes out without a question, actual plan through the same `decide` as a run; `ask` opens the question remembering what confirming sends; `send_explain` (new query id, results retired, no history record); `busy`, `clear_results`, `set_on_screen` shared by run and plan paths |
| `src/ui/app/view.rs` | results area: `Plan` tab (`PLAN_TAB`) next to the result tabs, selected when a plan arrives; body draws `show_plan` per plan or the grid (`show_set`); `show_confirm` answers a run or a plan request; `plan_error` in the status line |
| `src/ui/app/export.rs` | export/copy menus and the cell viewer only act while a result set is on screen (`set_on_screen`) |
| `src/ui/app/tests/plan.rs` | 5 new tests (see below) |
| `src/ui/app/tests/{mod,run,gate,export}.rs` | follow the renamed selection field (`tab`, `ResultsTab::Set(n)`) and `confirm.dialog` |

## Tests (each one verified to fail when the behaviour is broken)

- `an_actual_plan_goes_through_the_run_gate_and_answers_with_a_plan_request` — gate bypass writes; confirming with a run runs it twice
- `an_estimated_plan_asks_nothing_and_spends_no_override` — a request that runs nothing blocked on a write question, spending the override
- `a_plan_event_shows_one_plan_per_statement_and_selects_the_plan_tab` — event parsed as one document / only the first plan kept; plan arriving without taking the tab; result tab clickable again
- `an_unparsable_plan_says_so_in_the_status` — refused showplan silently shown as an empty tab
- `a_plan_of_a_replaced_query_changes_nothing` — late plan of a replaced query takes the tab and its failure is blamed on the running query

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy no warnings, `552 passed; 0 failed; 4 ignored` (lib), integration `2 passed`, 43 ignored (live-target tests). No `unwrap`/`expect` outside tests, no `#[allow(..)]`, no `Cargo.toml` change, no server touched.

## Decisions / open

- A plan request is **not recorded in history** — Ctrl+L / Ctrl+Shift+L do not fill the query log. Asserted in the first test; an actual plan on a writable connection does run its script, so if the log should show that, `send_explain` needs `record(&sql)`.
- The write override is **not spent by an estimated plan** (it runs nothing); an actual plan that opens a question does spend it, as a run does.
- A plan request starts a normal query id, so Cancel works during a plan and events of an older query are ignored.
- Plans are kept per query on screen, not per editor tab: `ui::tabs::Tabs` is still not wired into the app (no card for it), so the `Plan` tab lives next to the result tabs of the latest query.
- Plan parse errors are shown as `the plan is not readable: <parser message>`; documents that did parse stay on screen.

KANBAN-DONE P-21
