# P-10 review — test-coverage, round 1

Scope: `git diff build...HEAD` (0c24721, `src/ui/app.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (314 passed).

## Findings

- `src/ui/app.rs:273` — the acc/prod default is tested only for `Production` (`a_sensitive_database_starts_confirming_writes_only_when_unset`, :2899). Dropping `Environment::Acceptance` from the `matches!` passes every test: the tests that connect as Acceptance (:2756, :2873) never send `ContextChanged`. AC3 names both environments, and on Acceptance this bug leaves writes unconfirmed without anyone noticing. Fix: add an Acceptance database to that test, or loop over both environments.
- `src/ui/app.rs:302` — the fail-safe branch is untested. When the setting cannot be read, a sensitive database must still confirm writes (`confirm_writes = sensitive`) and show `confirm writes is not shown: …`. Changing it to `false` passes every test, and that silently turns off the safety gate on prod when the store breaks. The suite already breaks the store with `DROP TABLE` (:1642); doing the same to `db_settings` plus a prod `ContextChanged` covers this. The same applies to the write failure at :289–293 (default not saved → off plus an error).
- `src/ui/app.rs:322-326` — a refused toggle (`set_confirm_writes` error) is untested. The bar must stay on the stored value and show `confirm writes is not saved: …`. If the code set `self.confirm_writes = on` before the match, the bar would show a protection the store never saved, and no test would fail. Fix: the same `DROP TABLE db_settings` setup in the toggle test.
- `src/ui/app.rs:334` — the `self.confirm.is_some()` guard is untested. If it is removed, a second run while the dialog is open replaces the question with another script, and no test fails. Fix: one assertion in `cancelling_the_dialog_sends_and_records_nothing`, a second `app.run(..)` before answering that leaves `dialog.sql()` and the channel unchanged.
- `src/ui/app.rs:2984` — `the_cancel_button_and_esc_ask_the_worker_to_stop` checks only that Cancel appears while a query runs, never that it is gone when idle. Showing Cancel (or taking Esc) at all times passes. Esc taken while idle would steal it from other widgets. Fix: one assertion that `show_editor_bar` draws no `CANCEL` before `run` and after `finish_query`.
- `src/ui/app.rs:628` — the `Confirm writes` label is hidden when there is no database. No test covers that, and `the_bar_shows_and_toggles_confirm_writes_for_the_current_database` (:2948) starts with a context already set. A label shown without a database would toggle nothing (`toggle_confirm_writes` returns early). Low; one `texts(show_connection)` before `ContextChanged` covers it.

Tests that catch nothing: none. The last assertion of `the_status_says_cancelling_until_the_worker_answers` is the only one that catches a missing `cancelling = false` reset in `drain_events`, so it stays.

VERDICT: rework
KANBAN-DONE P-10
