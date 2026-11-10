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
KANBAN-DONE P-10
