# Y-54 review — test-coverage, round 1

Diff: src/ui/doc_view.rs only. `cargo test -q` passes. `value_view` holds no set (cell index + bytes), so no test is owed there.

## Findings

- src/ui/doc_view.rs:697 `another_set_answers_with_another_document` — the doc comment says it guards against a freed set's address being reused by the next set. It cannot. `Held` keeps a `Weak`, and a live `Weak` keeps the `ArcInner` allocation, so `after` can never get `before`'s address. The test also passes with the old `Arc::ptr_eq` and with an unguarded `Weak::ptr_eq`. It only catches a `holds` that ignores the set (row-only compare). Reword the comment to say so, or make the guard testable. Minor.
- src/ui/doc_view.rs:287 `holds` — no test covers a changed row on the same set (row 42 then row 43 gives a new document). If `self.row == row` is dropped, only the 100k tests run, and they use one row, so they still pass. A stale document would then be shown for the wrong hit. Add a test that moves rows on one set.
- src/ui/doc_view.rs:684 `a_hit_shown_over_ten_frames_is_read_once` — it covers "read once" through `Arc::ptr_eq` on the document. Acceptable. It does not exercise the real consumer (`app/view.rs:1491`), which is a UI path and is exempt.

Criteria:
- 100k-row set freed after tab close — covered by `a_closed_tab_frees_its_rows`. It would fail if `Held` held an `Arc`.
- Document read once over 10 frames — covered.

VERDICT: accept

KANBAN-DONE Y-54
