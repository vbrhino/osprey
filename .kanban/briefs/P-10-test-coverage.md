# Review brief P-10 — facet: test-coverage

You review ONE facet of card P-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want an `Allow writes for next run` toggle on read-only connections, a confirmation before writes on databases that ask for it, and a Cancel button for a running query, so that I stay safe without losing control.

## Scope

- `src/ui/app.rs`: toggle, dialog flow, confirm-writes default and toggle in the connection bar, Cancel button and Esc, tests

## Out of scope

- the explorer's confirm toggle (P-18)

## Acceptance criteria

- [ ] the editor bar of a read-only connection shows the toggle; it resets after the next run is sent or cancelled in the dialog
- [ ] a run goes through `decide`; `Confirm` opens `ConfirmDialog`; confirm sends `Execute` with the decided `allow_write` (true for `Override`), cancel sends nothing; history records only sent runs
- [ ] on `ContextChanged` to a key with no stored setting while the connected profile is `Acceptance` or `Production`: `set_confirm_writes(key, true)`; otherwise nothing is stored (unset = off)
- [ ] the connection bar shows `Confirm writes: on/off` for the current database and toggles it
- [ ] while a query runs: a `Cancel` button and Esc set `worker.cancel`; the status shows `cancelling…` until the worker answers
- [ ] tests on test channels: override flow sends `allow_write: true` once; confirm-writes flow sends nothing on cancel; the acc/prod default is stored only when unset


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

# P-10 review — test-coverage, round 2

Scope: the fix commit aef9eb5 against the round 1 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (318 passed).

## Round 1 findings

- Acceptance default (:273): fixed. The test loops over Acceptance and Production.
- Unreadable setting, fail-safe (:302): fixed by `an_unreadable_setting_still_confirms_a_sensitive_database`. Default not saved: fixed by `a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so`, using a `CHECK` table that reads empty and refuses every insert.
- Refused toggle: fixed by `a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is`, which fails if the bar flips before the store answers.
- `confirm.is_some()` guard: fixed. A second `run` while the question is open must leave the dialog's `sql()` unchanged.
- Cancel and Esc while idle: fixed. Before the run and after it ends: no `CANCEL` drawn, and Esc does not set the flag.
- Label without a database: fixed.

## New finding in the fix

- `src/ui/app.rs:272` — `retire_run_state` drops the open question (`self.confirm = None`) on `Disconnected` and `Connected`, but no test covers that half. `a_database_switch_or_a_new_connection_retires_the_question_and_the_override` (:3092) has a question open only for the `ContextChanged` step. By the `Disconnected` and `Connected` steps the question is already gone, and those steps assert only `override_on`. If `self.confirm = None` is removed from `retire_run_state`, every test still passes. Why it matters: a connection that drops while the dialog is open keeps the question. Confirming it then sends the script with `allow_write: true` after the user reconnects, possibly to a different server. Fix: open the question again (`app.override_on = true; app.run(..)`) before the `Disconnected` and `Connected` steps, and assert `app.confirm.is_none()` and that nothing was sent.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
