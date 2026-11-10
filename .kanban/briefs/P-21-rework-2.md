# P-21 — App: Explain and the plan tab

You implement card P-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-21-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire `EditorAction::Explain` and `Event::Plan` into `src/ui/app.rs`.

## Boundaries
Only `src/ui/app.rs`.

## Acceptance criteria
- [ ] `Explain` actions go through the same run gate as runs (actual plans can write); estimated plans skip the confirm dialogs
- [ ] `Plan` events parse with `parse_showplan`; the results area gets a `Plan` tab next to the result tabs (selected when a plan arrives); a parse error shows in the status
- [ ] the plan shows with `show_plan`, one per statement

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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



