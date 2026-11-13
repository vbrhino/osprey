# Y-16 review — test-coverage r1

`cargo test -q` passes. Scroll-to-last-row tests for ES and Redis exist in index_tree.rs and key_tree.rs, now wrapped in `in_panel_scroll`.

Findings:
- src/ui/conn_tree.rs `a_long_tree_fills_the_panel...` — the only bound is `last > 800 - 26`. It has no upper bound and no check that rows are clipped to the panel, so rows painted past the panel bottom still pass. Weak; add `last <= 800 + one row`. Low severity.
- src/ui/conn_tree.rs, same test — the 100,000-key criterion is met via "rows drawn < 200" (the allowed alternative). Draw time is not measured. Acceptable.
- src/ui/conn_tree.rs `a_list_longer_than_the_panel...` — the bar is detected by "filled rect of width 6.0 ±0.5" and only in the first frame. This depends on the egui `solid()` default width, so an egui upgrade or style change breaks the test without a behaviour change. It does fail if `ScrollStyle::solid()` is removed, so it is valid. Low severity.
- src/ui/conn_tree.rs `edge_hints` — no test that both hints are absent when the content fits (the always-draw-hint bug). The top hint is covered, and the bottom hint only via "gone at end". Low severity; one assertion on a short list would close it.
- src/ui/index_tree.rs `show` (first/last window computation) — the pure arithmetic is covered only by the pre-existing scroll-to-end test. Mid-list rows (offset not at 0 or at the end) are not asserted. An off-by-one in `first` would show up only as a blank gap mid-scroll. Low severity.
- The `in_panel_scroll` helper is copied verbatim into explorer.rs, index_tree.rs and key_tree.rs tests; the production wrapper lives in conn_tree.rs. If the real wrapper changes, the three copies drift and the unit tests stop reflecting the panel. Consider one shared test helper. Low severity.

All four acceptance criteria except the UAT PNG (the overseer checks it) have a failing-capable test.

VERDICT: accept

KANBAN-DONE Y-16
