# Review brief P-21 — facet: test-coverage

You review ONE facet of card P-21. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Ctrl+L to show the estimated plan and Ctrl+Shift+L to run with the actual plan, so that tuning is one keystroke.

## Scope

- `src/ui/app.rs`: Explain actions, plan results, tests

## Out of scope

- comparing plans (deferred)

## Acceptance criteria

- [ ] `Explain` actions go through the same run gate as runs (actual plans can write); estimated plans skip the confirm dialogs
- [ ] `Plan` events parse with `parse_showplan`; the results area gets a `Plan` tab next to the result tabs (selected when a plan arrives); a parse error shows in the status
- [ ] the plan shows with `show_plan`, one per statement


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

# P-21 review — test-coverage r1

fmt, clippy, tests green (552 passed).

Findings:

- src/ui/app/run.rs:~125 (`explain`, `Gate::Run` arm) — no test: an actual plan the gate allows (dev / confirm off) sends `Explain{actual:true}` at once. Only the Confirm path and the estimated path are covered. A swap to `send_explain(sql,false)` or a dropped gate would pass `an_actual_plan_goes_through_the_run_gate…` only if the confirm arm stays intact.
- src/ui/app/run.rs:~125 (`Asked::ActualPlan` + `ConfirmKind::Override`) — no test: ticking the override, then an actual plan: the question opens, `override_on` is spent, confirming sends an `Explain` (not an `Execute`) and the plan request carries no `allow_write`. The existing test only covers `ConfirmKind::Write`.
- src/ui/app/run.rs:`busy` via `explain` — no test that `explain` is ignored while a query runs, a question is open, or no server is connected. Only `run` has this test; `explain` has its own copy of the call.
- src/ui/app.rs:`show_plans` — partial parse not tested: two documents, first valid, second refused → the valid plan stays, tab = Plan, status shows the error. The doc comment promises this; the one error test uses a single bad document.
- src/ui/app.rs:`show_plans` — `if !self.plans.is_empty()` guard: the error test asserts `plans.is_empty()` but not `tab` unchanged (still `Set(0)`). An unconditional `tab = Plan` would show an empty plan tab and pass.
- src/ui/app/run.rs:`clear_results` — no test that a new run/explain after a plan on screen drops `plans`, `plan_error` and resets the tab to `Set(0)`. A stale plan tab on the next query goes unnoticed. `a_query_starts_only_when_connected_and_idle` only checks `Set(2)` → `Set(0)`.
- src/ui/app/run.rs:`send_explain` — the "not logged" and "retires results" behaviour is asserted only via the confirm route; the direct estimated route (`explain(.., false)`) asserts neither history empty nor a fresh query id / `query_sql`. A `record(&sql)` added to `send_explain` would only be caught on the actual-plan path.
- src/ui/app/export.rs:`show_result_menus`/`show_cell_viewer` — no test that the export/copy menus and cell viewer are skipped on the Plan tab (previously `selected_set` indexed a set; now `set_on_screen()` gates it). Regressing to index 0 would export set 0 while plans are on screen. `set_on_screen` is a pure helper and untested.
- src/ui/app/view.rs:`show_results` — plan tab absent when `plans` is empty (a normal select) is not asserted; and the early return `sets.is_empty() && plans.is_empty()` is untested for a plan-only result (estimated plan: no result sets, `session.sets` empty). The one drawing test always has a result set; the estimated-plan case (Ctrl+L, no rows) is the main use case of the card and is untested end to end.
- src/ui/app/tests/plan.rs `a_plan_event_shows_one_plan_per_statement…` — asserts plan text via drawn strings only; fine, but the Plan tab's click-back is tested while clicking the Plan tab itself (from Set → Plan) is not.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
