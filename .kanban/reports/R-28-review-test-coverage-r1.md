# R-28 review — test-coverage, round 1

Checked: `git diff build...HEAD`; ran the new test in a scratch copy. Mutation (delete `widget_info` in `theme::icon_label`) → `the_profile_tree_names_its_lock_and_plugs_by_meaning` FAILS (glyph-only nodes `\u{e2fa}`, `\u{eb5a}`, "Read only" missing). So the core criterion (AccessKit walk, no private-use-only node, buttons and labels) is guarded.

Covered:
- AC2: `all_labels` walks Button labels + Label values; `only_glyphs` over U+E000–U+F8FF; fixture made read-only so lock appears; "Read only" and "Connected" asserted present.
- AC3: mixed labels (`\u{e3e2} Result 0 …`) are not glyph-only → pass unchanged; nothing in the diff alters them.
- Caret click toggling after the `index_tree` switch to `icon_label` (Sense::click kept): existing `index_tree` tests click `CARET_RIGHT`/`CARET_DOWN` and still pass.

Findings:
1. `src/ui/app/tests/accessibility.rs:162` — the AccessKit walk runs on an app with no index (ES) tree, so the `Expand`/`Collapse` carets in `index_tree.rs:271-278` are never in the walked tree. Reverting them to a bare glyph label would pass every test. The card's own scope lists `index_tree.rs`; the story names carets. Add a kittest (or extend `index_tree` unit test with an accessibility-tree check) that has an index entry open and closed and asserts `Expand`/`Collapse` names.
2. `src/ui/app/tests/accessibility.rs:162` — "Not connected" (`conn_tree.rs` closed-profile branch, `PLUGS`) is neither asserted nor reachable by `only_glyphs` unless a closed profile is in the fixture; the fixture opens its only profile. A regression of that branch to a bare glyph goes unseen. Add a closed profile to the fixture (or a second test) and assert `Not connected`.
3. `src/ui/filter_bar.rs:80` — `Filter` funnel name is covered only indirectly by `only_glyphs` (if a filter bar is drawn in the fixture); no assertion that the name `Filter` exists. Minor; also outside the card scope list (extra change, fine). Optional: add `"Filter"` to the asserted names.
4. `src/ui/theme.rs:127` — hover text from `icon_label` (AC1: "hover text `name`") is untested; only the AccessKit name is. Dropping `.on_hover_text(name)` passes all tests. Low severity; a small kittest on `icon_label` alone (hover → tooltip text present) would pin it.
5. Scope note: `key_tree.rs` and `explorer.rs` are named in the card scope but have no change and no glyph-only label found (`explorer.rs` uses `"{icon} text"` mixed labels, allowed by AC3). No test needed; confirm intentionally untouched.

Findings 1 and 2 leave two of the card's three named glyph families (caret, closed plug) unguarded by any failing test, so the AC2 "walks … an app with an open profile tree" is met only for lock + connected plug.

VERDICT: rework

KANBAN-DONE R-28
