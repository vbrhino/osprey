# P-10 — implement report (r1)

Branch `kanban/P-10`, commit `0c24721` — `P-10: run gate, confirm-writes and cancel wired into the app`.
Only `src/ui/app.rs` changed (+574/−8). Not pushed.

## What changed (`src/ui/app.rs`)

| Piece | Now |
| --- | --- |
| run flow | `run` calls `run_gate::decide(sql, read_only, override_on, confirm_writes)`; `Gate::Run` → `send_run`, `Gate::Confirm` → `ConfirmDialog` in `App::confirm`. `run` also ignores a request while a dialog is open. |
| `send_run(sql, allow_write)` | the only place a run is recorded and sent: override spent, `record`, `start_query`, `Execute { allow_write }`. |
| dialog answer | `show_confirm` (drawn every frame from `App::ui`): `Some(true)` → `send_run` with `allow_write = kind == Override`; `Some(false)` → nothing sent, nothing recorded; `None` → dialog stays. |
| override toggle | `show_editor_bar`, drawn above the editor inside the `editor` panel: `Allow writes for next run` on a read-only connection only; reset when the question opens and when its run goes out. |
| confirm-writes | `load_confirm_writes` on `ContextChanged`: stored value wins; unset + `Acceptance`/`Production` → `set_confirm_writes(key, true)`; unset elsewhere → nothing stored (off). Cached in `confirm_writes`, reset on `Connected`/`Disconnected`. |
| connection bar | `Confirm writes: on/off` as a selectable label for the current database; clicking it calls `toggle_confirm_writes`, which writes the store and only then flips the label. |
| cancel | `show_editor_bar` draws `Cancel` while a query runs; button or Esc (`consume_key(NONE, Escape)`) → `request_cancel` sets `worker.cancel`. `cancelling` is cleared in `drain_events` once the session stops running; the status line shows `cancelling…` while it is set and the query still runs. |

App state added: `override_on`, `confirm`, `confirm_writes` (cache the bar draws and `decide` uses — the store is not read per frame), `cancelling` (the flag alone cannot answer "until the worker answers": the worker only clears it at the start of the next command), `settings_error` (a refused read/write of the setting is shown in the status line like the other store failures, and the bar then keeps what the store holds).

## Acceptance criteria → test

| Criterion | Test |
| --- | --- |
| toggle in the editor bar, resets after the run is sent or cancelled | `the_editor_bar_offers_the_override_only_on_a_read_only_connection`, `the_override_toggle_asks_once_and_sends_allow_write_for_that_run_only` |
| run goes through `decide`; confirm sends the decided `allow_write`; cancel sends nothing; history only sent runs | the two override tests, `cancelling_the_dialog_sends_and_records_nothing`, `confirming_a_write_question_sends_no_override` |
| acc/prod default stored only when unset | `a_sensitive_database_starts_confirming_writes_only_when_unset` |
| bar shows and toggles `Confirm writes: on/off` | `the_bar_shows_and_toggles_confirm_writes_for_the_current_database` |
| Cancel button and Esc set `worker.cancel`; `cancelling…` until the answer | `the_cancel_button_and_esc_ask_the_worker_to_stop`, `the_status_says_cancelling_until_the_worker_answers` |

New tests run on the test channels (`app_on_test_channels`) and drive the real widgets: `frame_of` + `press_and_release` click the drawn labels, `esc()` presses Esc.

## Mutation check — each new test fails on the bug it names

| Mutation | Result |
| --- | --- |
| `override_on` never reset | `the_override_toggle_asks_once…` FAILED |
| dialog cancel sends the run | `cancelling_the_dialog_sends_and_records_nothing` FAILED |
| `allow_write = true` for every confirmed run | `confirming_a_write_question_sends_no_override` FAILED |
| toggle drawn on every connection | `the_editor_bar_offers_the_override_only…` FAILED |
| checkbox drawn but not bound to `override_on` | `the_editor_bar_offers_the_override_only…` FAILED |
| stored setting ignored on `ContextChanged` | `a_sensitive_database_starts_confirming_writes…` FAILED |
| prod default stored over a stored "off" | same test FAILED (`a stored choice is left alone`) |
| bar toggle never writes the store | `the_bar_shows_and_toggles_confirm_writes…` FAILED |
| `request_cancel` never sets the flag | `the_cancel_button_and_esc_ask_the_worker_to_stop` FAILED |
| Esc not wired | same test FAILED |
| `cancelling` never cleared | `the_status_says_cancelling_until_the_worker_answers` FAILED |

Source restored after each.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green after `cargo clean -p mssql-ui` (shared `target-dir`: without a forced rebuild the numbers can be another worktree's crate). Clippy: no findings with `-D warnings`. Unit: `314 passed; 0 failed; 3 ignored`. Examples: `2 passed`. `tests/live.rs`: `30 ignored` — never run, nothing touched port 1433.

## Left open

- **P-18 must keep the cache in sync**: the explorer's `SetConfirmWrites` writes the store directly; the app has to push the new value into `confirm_writes` when it applies that action, or the bar and `decide` keep the old one.
- `decide` reads the cached `confirm_writes`, not the store: two windows on one database would drift. One connection per app today, so not handled.
- A setting that cannot be read is treated as `on` for an acc/prod database (fail closed) and shown in red; elsewhere it stays off. Not in the criteria, chosen deliberately.
- The dialog is opened with the run request and drawn in the same frame; a Ctrl+Enter arriving in the very frame a dialog is answered can queue a second question. `run` ignores requests while a dialog is open, so no two dialogs are ever open.
- `Explain` still has no gate/confirm/cancel wiring (P-06); the editor bar only carries the run path.

KANBAN-DONE P-10
