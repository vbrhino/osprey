# M-13 review — test-coverage, round 2

Scope: fix commit `799b600` (`src/ui/app.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all clean; 88 lib tests passed, 8 of them in `ui::app`.

## Round-1 findings

1. Width cache: fixed. `run()` now clears `widths` (`app.rs:68`), and the cache step is a helper, `ensure_widths` (`:80-93`).
   - `a_new_query_drops_the_widths_of_the_one_it_replaces` fails without the `widths.clear()`: the old 3-entry vec survives `resize(1)` and the test asserts 5.
   - `a_set_is_sampled_once_and_only_once_it_has_rows` checks that a set with no rows gets no widths, and that more rows later don't resample.
   - `show_results` now passes flat widths for a set with no rows, so `show_grid`'s check that widths match the column count holds.
2. Events: fixed. The test helper now returns the events sender.
   - `a_connect_failure_shows_in_the_form_and_a_connect_clears_it` covers the connect error showing in the form.
   - `one_drain_hands_over_every_queued_event` queues three events and checks that one `drain_events` call hands over all of them.
3. Stopped DB thread: fixed. `a_command_to_a_stopped_db_thread_fails_the_query` drops the receiver and asserts `Status::Failed`.
4. Weak run test: fixed. It now asserts `is_running()`, checks that the status stays `Idle` when not connected, and checks that `selected_set` goes from 2 back to 0.
5. Status format: fixed. `status_text` is now a pure function, tested for all four states including `"10 rows in 1.50 s"`.

## New in the fix

- `app.rs:56` — `Event::Disconnected` now clears `form.error`, and no test covers that line. Removing `| Event::Disconnected` fails no test. It is a minor gap, not a defect, and is not blocking. If someone touches the file again, add a `ConnectFailed` → `Disconnected` → `form.error == None` step to the connect-error test.

VERDICT: accept
KANBAN-DONE M-13
