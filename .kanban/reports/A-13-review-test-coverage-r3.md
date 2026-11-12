# A-13 review r3 — test-coverage

`cargo test -q` passes (1418 unit tests, 0 failed; live tests ignored without MSSQL env).

r2 findings after the merge of `build` (implement r5):

- `messages.clear()` on a new run — still covered. `src/ui/tabs.rs` start test pushes a `TabMessage` and asserts it is gone.
- `QueryFailed` fallback — still covered. `a_failure_without_a_batch_error_is_listed_in_messages` asserts `[Error("connection reset")]`.
- Stale event — still covered. `a_message_of_a_replaced_query_is_dropped`.
- Messages slot gate — still covered. `the_messages_slot_shows_only_with_messages`.
- Merge changes: `tests/messages.rs` now sends `Info` plus `Messages` through `say()` like the worker; assertions (statistics selects the tab, raw text kept, other query dropped, off-screen tab) still fail if the behaviour breaks. The failure-listed-once test covers the `contains` dedup of `QueryFailed` against `BatchError`.
- Live tests for the three acceptance criteria (PRINT, rows affected under override, two errors) are present and `#[ignore]`d as the suite requires.

No new defect from the merge.

VERDICT: accept

KANBAN-DONE A-13
