# Y-46 review — test-coverage (r1)

Ran `cargo test -q`: green. All four acceptance criteria have a test that would fail if the headline behaviour broke. The findings below are gaps around them.

## Findings

1. `src/ui/app/views.rs:192` (`save_index_views_when_due`), `tests/index_views.rs:96` (`write_now`) — the 1 s debounce has no test. `write_now` backdates `written` and always writes. Nothing checks that a change inside the window is not written, that three changes make one write, or that the pending view is written once the second has passed. A bug that writes on every frame, or never defers, passes. Needs a test that changes a field, calls `save_index_views_when_due` without backdating, and asserts the store is still empty. Then backdate, call again, and assert the row.

2. `src/es/index_query.rs` (`IndexView::json`/`parse`/`of`, `op_code`/`op_of`/`kind_code`/`kind_of`) — pure helpers with no unit test. The store test round-trips one chip (`Equals`/`keyword`) and one order (`descending = true`). Untested:
   - the other six `FilterOp`s and four `ValueKind`s round-tripping, where a typo in a code pair loses chips silently;
   - `order` with `descending = false`;
   - a chip with an unknown op or kind being dropped while the others survive;
   - `of` keeping `types` only for fields a chip or the order names. A bug that stores every type, or drops them, is not caught.

3. `src/ui/app/views.rs:56-100` (`Layout::drawn/hide/show/shift`, `drawn_columns`) — pure helpers, tested only indirectly through two UI paths. Not covered:
   - `show` of a hidden field (the menu's second checkbox loop);
   - `shift` at the first or last place (the bounds guards);
   - a saved layout against changed fields: a field the index lost is not drawn, and a new field is appended and not hidden. This is the main reopen edge case, since mappings change.
   Direct unit tests are cheap here.

4. `src/ui/grid.rs:621-1000` — the layout remap has one test (`a_view_of_the_columns_draws_them_hidden_and_in_its_order`). It covers draw order and the Sort click only. Untested, and each could break independently:
   - `arrow_move` over a reordered or hidden layout (`layout[here…]`);
   - width mapping between set order and drawn order on a resize drag or double-click fit (`widths[*col] = given[position]`). A mix-up would resize the wrong column once a view is active;
   - the selection filter `layout.contains(&cell.col)` for a hidden column.

5. `tests/index_views.rs:253` — the failing-store test covers only a refused write. Untested:
   - the refusal clearing and the write retrying once the store works again (`pending` must stay set; the retry is not tested);
   - a refused read in `load_index_view`: the tab must still open, with the "index view is not shown" message;
   - a refused clear in `reset_index_view`: the tab must still reset, with the "index view is not reset" message.
   The card says the tab keeps working when the store fails, and only the write path is pinned. The `.and_then(IndexView::parse)` swallowing an unreadable row is covered in the store test but not at tab level.

6. `tests/index_views.rs:176` (`reset_view_draws_every_field_again…`) — does not check that the reset sticks. After `Reset view`, it never runs `write_now` and re-reads the store. A reset that leaves `pending` or `saved` populated would write the old view back on the next frame. It also does not check that a reset with a changed order (not only hidden fields) restores the original order; the order test and the reset test are separate.

7. `src/ui/app/panels.rs:267` (`has_index` gate) — no test that opening a second tab on an index already open does not reload the view over the first tab's unsaved changes. No test for `Tabs::has_index` either.

8. `src/ui/app/search.rs:105` (`saved_types` as base for `shown_types`) — no test that a reopened chip is typed from the saved `types` before the cluster answers. In `on_index_tab` the mapping is always answered first, so the type fallback in `shown_types` and `index_types` never runs. A bug that ignores the saved types passes.

9. `tests/index_views.rs:112` (`a_reopened_index_keeps…`) — does not assert the order or `descending` part of the view. No UI test sorts, reopens and checks the sort. The card says "hidden/ordered columns, filters and sort"; the sort is covered only as one stored order field in the store test.

10. Test hygiene: `a_view_is_kept_per_cluster_and_index…` and `an_unreadable_view_reads_as_none…` partly overlap on cluster isolation. That is acceptable. `rows(&store)` uses SQL string concatenation just to count rows, which is noisy but harmless. No action needed.

## Verdict

The four acceptance criteria are each pinned. The gaps are edge cases. The debounce (1) and the failing-store paths other than write (5) are the largest and are named behaviours of the card. They are worth a follow-up but are not defects in the headline behaviour.

VERDICT: accept

KANBAN-DONE Y-46
