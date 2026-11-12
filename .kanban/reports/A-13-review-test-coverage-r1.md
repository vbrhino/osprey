# A-13 review r1 — test-coverage

`cargo test -q` passes (live tests are `#[ignore]`, not run here).

Findings:

- src/ui/tabs.rs:374 — `messages.clear()` on a new run has no test. If it regresses, the Messages of the previous run stay and mix with the new run's. Add a test: fill messages, start a new run in the tab, assert empty. Same shape as the existing `sets`/`plans` clear.
- src/ui/app/events.rs:288-293 — the `QueryFailed` fallback has only its dedupe half tested (error already filed by `BatchError`). The branch "driver error without a preceding `BatchError`" (a connection loss, say) is untested. Deleting the fallback would leave every test green and a failed query would show an empty Messages tab. Add a test: `QueryFailed` alone leaves `[Error(msg)]`.
- src/ui/app/events.rs:183-194 / `note` — stale or foreign events are not covered. The test checks the wrong tab on screen, but not an event whose `query_id` is not running (an old query, after cancel or rerun), nor one for another profile. A `note` that ignores `running()` would still pass. Add one case: an `Info` with a stale `query_id` is dropped.
- src/ui/app/view.rs:243 (`result_slots`) — the pure slot builder has no test for the Messages slot: shown when `messages` is non-empty, absent otherwise, and ordered after Plan and before Details. The AC "shows `hello` in Messages" depends on this gate; a flipped condition would hide the tab and no test fails (live tests assert events only, not the UI).
- tests/live.rs:1201-1266 — the live tests assert worker events only, not that the UI receives them. That is acceptable given the unit test, but nothing links the two. The "rows affected" text (`format!("{rows} rows affected")`, view.rs `show_messages`) is untested, and not unit-testable without extracting a pure formatter. Optional: extract `fn message_text(&TabMessage) -> String` and test it ("1 rows affected" wording included).
- tests/live.rs:1259 (`every_error_of_a_batch_reaches_the_ui`) — asserts `errors.len() == 2` over `messages_of`, which also counts Info/rows events. Safe for this SQL, but it would not catch a worker that emits the first error twice and drops the second, since only `[0]` and `[1]` contents are checked. Low risk; ok.

The first three can break behaviour silently, so they are the real gaps. The slot test is the fourth.

VERDICT: rework

KANBAN-DONE A-13
