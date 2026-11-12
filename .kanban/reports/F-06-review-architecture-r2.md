# F-06 review — architecture (round 2)

fmt, clippy -D warnings, tests: pass (1338 passed).

Round-1 findings:
1. Highlight not drawn — fixed. `GridView.changed` is fed from `Refresh::changed()` in `view.rs` and tinted in `grid.rs`. Source-row indices stay correct under local sort. `grid.rs` is outside the card's files but the highlight needs it; accepted.
2. Hidden tab keeps refresh — fixed. `refresh_step` retains only the active tab's refresh, so a hidden tab stops it.
3. Wrong script from global `query_sql` — fixed. `start_refresh` takes `tab.editor.text`, and the `delta_key` is parsed once at start.

New defects from the fixes: none. (Minor, not blocking: `changed.contains` is linear per cell; the set is small.)

VERDICT: accept

KANBAN-DONE F-06
