# Y-59 review: test-coverage, r1

Ran `cargo test -q`: 2036 passed, 0 failed. No existing test edited (no removed assert/test lines in the diff).

Findings:

- src/ui/key_tree.rs (test `scrolling_a_long_key_list_asks_egui_for_no_new_focus_ids`) — the 10 000 keys are `key0000`..: no colon, so all are leaves. The changed code (folder header named by slot via `CollapsingState` + `make_persistent_id(("keys", slot))`) is never drawn in the id-bound test. A regression back to a prefix-named folder header would pass. Use keys like `a{n}:x`, so 10 000 folders scroll past.
- src/ui/grid.rs (test `scrolling_a_million_rows_...`) — one column, no `leading`/row-number path in view of the assertion `first.len() > 20`; the row-number `interact` (`place.with(("row", slot))`) and the multi-column `("cell", slot, at)` are not separately guarded. A bug that keys the row-number target by `display` passes only if the first-screen count already exceeds 20 from cells. Add a second column and assert ids per frame stay constant (`ids.len()` per frame, not just the union).
- src/ui/grid.rs — no test that the slot-derived ids stay correct after scrolling: click on slot k after scroll selects row `display`, not the row first drawn in that slot (stale-id risk: interaction state like drag/press carried across a scroll into a re-used id). Existing click/drag tests run on unscrolled screens only.
- Acceptance "perf numbers before/after in the report": not a test; not verifiable here (`perf_load` run not done by this facet). `grid_forms_1m_warm` is a new scenario with no assertion in `cargo test`; thresholds (RSS < 32 MiB, p95 ≤ 4 ms) are enforced by nobody.
- src/ui/mod.rs `focus_ids` — helper counts nodes supporting `Action::Focus` from accesskit. Relies on `ctx.enable_accesskit()` in every caller; a caller that forgets gets an empty set and `first.len() > N` catches it. OK, no finding.

Per-list: explorer, index_tree, topic_tree tests have an id-bound test plus a floor on `first.len()`; adequate (topic/index use flat items — same caveat for any nested/folder rows they changed).

VERDICT: rework

KANBAN-DONE Y-59
