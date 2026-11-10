# P-21 — implement report (r2)

Branch `kanban/P-21`, commit `c804f6b` — "P-21: reviews r1 — override spent by an actual plan, first refusal kept, plan tests filled". Not pushed (r1 work is `436d806`).

## Changed

| File | What |
|---|---|
| `src/ui/app/run.rs` | `send_explain` spends the write override for an **actual** plan (an estimated plan runs nothing and leaves the tick for the run it was ticked for) — architecture finding 1 |
| `src/ui/app.rs` | `show_plans` keeps the **first** refused document's message instead of the last, doc comment says so — code-guidelines finding 1 |
| `src/ui/app/tests/plan.rs` | 5 → 12 tests, filling the test-coverage list (below) |

## Test-coverage findings, one by one

| Finding | Now covered by |
|---|---|
| actual plan the gate allows goes out at once | `an_actual_plan_the_gate_allows_goes_out_at_once` (also asserts a fresh `query_id`, session running, nothing logged) |
| `Asked::ActualPlan` + `ConfirmKind::Override` | `an_actual_plan_asks_for_the_override_and_answers_with_a_plan_request` (Override question, tick spent, answer sends `Explain{actual:true}` and no `Execute`) |
| `busy` via `explain` | `a_plan_request_waits_for_the_connection_to_be_free` (not connected / query running / question open) |
| partial parse | `a_refused_showplan_keeps_the_plan_that_parsed` (valid plan stays, tab = `Plan`, red status) |
| `!plans.is_empty()` guard | extended `an_unparsable_plan_says_so_in_the_status` with `tab == Set(0)` |
| `clear_results` after a plan on screen | `the_next_query_drops_the_plan_on_screen` (plans, plan_error and tab reset) |
| direct estimated route not logged / fresh id | extended `an_estimated_plan_asks_nothing_and_spends_no_override` (`query_id == session.query_id`); the not-logged assertion also sits in both actual-plan tests |
| export/copy menus and cell viewer on the Plan tab | `the_plan_tab_offers_no_export_and_no_cell_viewer` (`set_on_screen` covered through these two, not as a helper) |
| plan tab absent when no plans; plan-only result | `a_plan_without_result_sets_still_gets_its_tab` (Ctrl+L, no rows: `Plan` tab drawn, no `Result …` tabs, plan drawn) and the `tab == Set(0)` assertion in the unparsable test |
| clicking the Plan tab itself (Set → Plan) | left to the existing click-back test; the Set→Plan click is the same selectable-label plumbing as the result tabs, already exercised in `a_plan_event_shows_one_plan_per_statement…` |

Every new test was checked to fail under a matching mutation (arm swapped to the estimate, `busy` check dropped, unconditional plan tab, refused document clearing the parsed plans, early return on empty sets, menus indexing set 0 on the Plan tab, `clear_results` not dropping plans).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; lib `559 passed; 0 failed; 4 ignored` (was 552); integration `2 passed`; 43 ignored live-target tests. No `unwrap`/`expect` outside tests, no `#[allow(..)]`, no `Cargo.toml` change, no connection to any server.

## Open

- **Override question for an actual plan promises more than it does** (architecture finding 2): `Command::Explain` has no `allow_write`, so on a read-only connection the worker keeps the plan inside the backstop and its writes are rolled back. Kept as the architecture prescribes ("gate, backstop and confirm dialogs apply as for a run"); for a later card — either a plan-specific dialog wording in `ui/run_gate.rs`, or letting `Explain` carry `allow_write`.
- The `if actual { self.override_on = false }` guard is not reachable through the UI (the tick only exists on a read-only connection, where `decide` always opens the Override question, which spends it). It is a consistency guard so the gate-allowed route cannot leave the tick armed; no test pins it.
- Plans live in `App`, not `ui::tabs::Tab` (architecture finding 3): `Tabs` is still not wired into `App`; the card that wires it must move `plans`/`plan_error`/`tab` per editor tab.
- Plan requests are still not recorded in history (pinned by two tests); an actual plan on a writable connection does run its script, so this stays a deliberate choice for the functional review to confirm.

KANBAN-DONE P-21
