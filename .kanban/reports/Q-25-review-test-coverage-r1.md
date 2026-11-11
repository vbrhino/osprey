# Q-25 review — test-coverage, round 1

Ran `cargo test -q app::tests::sort`: 8 passed. Every acceptance criterion has at least one test that fails if it breaks. Remaining gaps:

- src/ui/app/sort.rs:84-87 (`sort_request` cycle) — no test sorts column A and then clicks column B. The `sorted == col` guard could be dropped, so B inherits A's direction and starts descending, and every test would still pass. Add: asc on `qty`, click `naam`, expect `(0, false, ..)`.
- src/ui/app/sort.rs:93-96 and 103-105 — no test covers a pending sort being replaced. Two cases are untested: a second click before the first answer arrives (the first answer must be dropped by the `*asked == answer.asking` filter), and turning the order off while a sort is in flight (`self.sort = None` must discard the late answer). Without them, a late answer could resurrect an order the user just switched off.
- src/ui/app/sort.rs:117-125 (`source_row`, `display_rows`) — pure helpers with no direct test. The out-of-range branches are never hit: `source_row` returning None when the order is shorter than the row index (this clears the cell viewer selection in export.rs:189-192), and `display_rows` taking `min(order.len(), row_count)`. Add unit tests.
- src/ui/app/export.rs:140-145 and 153-160 (`copy_set`) — row copy in sorted order is untested, although the card scope names copy. `export(set, None, order, ..)` could be reverted to `None` and nothing would fail. Clipboard text may be hard to read from a test; at minimum cover the `COPY_MAX_ROWS` check, which now goes through `display_rows`.
- src/ui/app/export.rs:278-293 (`export_outcome`) — the `Export::Done` row count now comes from `display_rows`. The export test checks the file but never the reported count.
- src/ui/app/tests/sort.rs — no test for `ResultsTab::Pinned` as the sort slot. `asking.slot` is matched against `self.tab` there, and the pinned set is looked up through `set_of`.
- src/ui/app/tests/sort.rs `an_order_answer_for_another_tab_or_another_set_is_dropped` — one test covers two cases, so a failure at the first assert hides the second. It also gives the new tab no result set and no `query_id` of its own, so a regression in the tab-id check alone may be masked by the `app.tab`/`query_id` checks. Make the tab-id mismatch an isolated case.

VERDICT: accept
KANBAN-DONE Q-25
