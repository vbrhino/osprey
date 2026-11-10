# P-10 — implement report (r2, rework)

Branch `kanban/P-10`, commit `aef9eb5` — `P-10: retire the open question with its connection and cover the store failures`.
Only `src/ui/app.rs` changed (+252/−42). Not pushed. r1 stays as `0c24721`.

## Findings fixed

| # | Reviewer | Finding | Now |
| --- | --- | --- | --- |
| 1 | architecture | an open `confirm` survives `Connected` / `Disconnected` / `ContextChanged`; Confirm would send the script, possibly with `allow_write: true`, to a context the dialog does not name | `retire_run_state()` (`confirm = None`, `override_on = false`, `confirm_writes = false`) on `Connected` and `Disconnected`; `confirm = None` on `ContextChanged` |
| 2 | architecture | `toggle_confirm_writes` copies `store_error` into `settings_error`, so the status line shows the same error twice | the no-store branch returns without touching `settings_error`; the doc says why |
| 3 | code-guidelines | `connected…is_some_and(\|p\| p.cfg.read_only)` written twice | `fn read_only(&self) -> bool`, used by `run` and `show_editor_bar` |
| 4 | code-guidelines (for functional) | `Event::Disconnected` reset `confirm_writes` but not `override_on` / `confirm` — an override or an open question carried into the next profile | covered by the same `retire_run_state()` |
| 5 | test-coverage | acc/prod default tested for `Production` only; dropping `Acceptance` from the `matches!` passed | `a_sensitive_database_starts_confirming_writes_only_when_unset` loops over `Acceptance` and `Production` |
| 6 | test-coverage | fail-safe branch untested (`Err` → `confirm_writes = sensitive` + `confirm writes is not shown: …`) | `an_unreadable_setting_still_confirms_a_sensitive_database` (`DROP TABLE db_settings` + prod `ContextChanged`) |
| 7 | test-coverage | write failure of the default untested (`→ off` + error) | `a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so` — helper `store_that_takes_no_settings` leaves a `db_settings` that reads empty and takes no insert (`CHECK (confirm_writes = 42)`) |
| 8 | test-coverage | refused toggle untested: bar must stay on the stored value and say `confirm writes is not saved: …` | `a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is` |
| 9 | test-coverage | `run`'s `confirm.is_some()` guard untested | `cancelling_the_dialog_sends_and_records_nothing` runs a second script while the question is open: `dialog.sql()` still `"DELETE FROM t"`, channel still empty |
| 10 | test-coverage | Cancel never asserted absent while idle; Esc while idle untested | `the_cancel_button_and_esc_ask_the_worker_to_stop`: no `Cancel` before the run and after the answer, and an idle Esc leaves the flag down |
| 11 | test-coverage | `Confirm writes` label hidden without a database untested | `the_bar_shows_and_toggles_confirm_writes_for_the_current_database` starts with a connection and no `ContextChanged`: no label drawn |

New tests: 4 (`an_unreadable_setting_still_confirms_a_sensitive_database`, `a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so`, `a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is`, `a_database_switch_or_a_new_connection_retires_the_question_and_the_override`); 4 extended. They drive the drawn widgets (`frame_of` + `press_and_release`, `esc()`), never a private helper alone.

## Mutation check — each new or extended assertion fails on the bug it names

| Mutation | Result |
| --- | --- |
| `Environment::Acceptance` dropped from the sensitive `matches!` | `a_sensitive_database_starts_confirming_writes_only_when_unset` FAILED |
| unreadable setting → `confirm_writes = false` | `an_unreadable_setting_still_confirms_a_sensitive_database` FAILED |
| refused default stays silent (`Err(_) => { confirm_writes = false; }`) | `a_default_the_store_refuses…` FAILED |
| bar flips before the store answer | `a_refused_confirm_writes_toggle…` FAILED |
| `run` without the `confirm.is_some()` guard | `cancelling_the_dialog_sends_and_records_nothing` FAILED |
| Cancel/Esc offered whether or not a query runs | `the_cancel_button_and_esc_ask_the_worker_to_stop` FAILED |
| toggle drawn without a database (`has_database` dropped) | `the_bar_shows_and_toggles_confirm_writes…` FAILED |
| `confirm = None` on `ContextChanged` and `retire_run_state`'s two resets dropped | `a_database_switch_or_a_new_connection_retires…` FAILED |

Source restored after each; r1's 11 mutations still hold (re-run of the suite below).

## Not changed, and why

- `into_sql()` on `ConfirmDialog` (code-guidelines, taste): it would add a public item to `ui/run_gate.rs`, outside this card's boundary (`src/ui/app.rs` only) and beyond the signatures `architecture.md` fixes. The one `sql().to_owned()` per confirmed run stays; P-09's report already flagged the same for the overseer.
- `CANCELLING.to_owned()` per frame while cancelling: the reviewer called it not actionable; `status_text` allocates the same way.
- `ConnectFailed` does not clear `confirm`: a question can only be open on a connection that is open, and a connection that drops reports `Disconnected`, which does clear it.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Run after `cargo clean -p mssql-ui` (shared `target-dir`: without a forced rebuild the numbers can be another worktree's crate). `cargo fmt --check` clean. Clippy: no findings under `-D warnings`. Unit: `318 passed; 0 failed; 3 ignored`. Examples: `2 passed`. `tests/live.rs`: `30 ignored` — never run, nothing touched port 1433. No `unwrap()`/`expect()`/`#[allow]` outside `mod tests`.

## Left open

- **P-18 must keep the cache in sync**: the explorer's `SetConfirmWrites` writes the store directly; when the app applies that action it has to push the value into `confirm_writes`, or the bar and `decide` keep the old one.
- `decide` reads the cached `confirm_writes`, not the store: two windows on one database would drift. One connection per app today.
- A setting that cannot be read is treated as `on` for acc/prod (fail closed) and shown in red; elsewhere off. Not in the criteria, chosen deliberately and now tested.
- `Explain` has no gate/confirm/cancel wiring yet (P-06); the editor bar carries the run path only.

KANBAN-DONE P-10
