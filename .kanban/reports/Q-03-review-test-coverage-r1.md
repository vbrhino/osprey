# Q-03 review — test-coverage, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (624 passed). No `#[test]` added/removed (count unchanged). No banned glyph left in `src/ui` outside comments and test data (`grid.rs:285` test data, `panels.rs:206,243` comments).

Findings:

- src/ui/explorer.rs:384,471,318,501 — no test covers the explorer star: `object_label` (star + name for starred rows/branches), the `★ Favorites` header, the `Favorite` context-menu entry. Before and after the card nothing asserts the star glyph is drawn there, so dropping `icons::STAR` (or the label job) from the tree stays green. AC1 says ★→STAR, and this is the largest rewrite (LayoutJob). Add one drawn-text test of a starred row/header, or assert the star segment colour.
- src/ui/app/tests/export.rs:125 — only Export is found by `menu_label(icons::EXPORT, EXPORT)`; the Copy menu button (`show_result_menus`) has no positive test (plan.rs:491 only asserts absence). AC2 "Copy buttons show `icons::COPY` before label" for the results menu can regress unseen. Add a test that the copy menu is drawn with `menu_label(icons::COPY, COPY)`.
- src/ui/app/tests/export.rs:125, plan.rs:487,491 — tests build the expected label with production `menu_label`, so they restate the implementation: a wrong order/caret (e.g. caret before word, missing `CARET_DOWN`) passes. Assert a literal, e.g. `format!("{} Export {}", icons::EXPORT, icons::CARET_DOWN)`, or test `menu_label` once.
- src/ui/app/tests/tabs.rs:574 — close of a pinned tab is found by `icons::X`; also matches any other X button, and the tab-close in `ui/tabs.rs:706` only checks `X` is drawn, not that it is the close of each tab. Weak but passes AC "close mark uses icons::X". Minor.
- src/ui/cell_view.rs:445 — cell viewer button compared with `format!("{} {COPY}", icons::COPY)`, fine; no issue.
- src/ui/history.rs:118-122 / settings.rs:109 — star colour/weak split is covered (panels.rs colour test, settings count test). OK.

VERDICT: rework
KANBAN-DONE Q-03
