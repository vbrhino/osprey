# Q-03 — Replace symbol glyphs with icons

You implement card Q-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Use `crate::ui::icons` for every symbol glyph in the UI. Find them with:
```
grep -rnP "[★☆▦▤📌⚠▶✓ƒ▾]" src/ui
grep -rn '"×"\|Export\|"Copy' src/ui
```
A filled star vs an empty star: Phosphor regular has one star; show a starred item with the STAR icon in
the accent colour (`ui.visuals().selection.stroke.color`) and an unstarred one with STAR in weak text, using
`egui::RichText`.

## Boundaries
Only `src/ui/**/*.rs`. A move of strings, not a redesign.

## Acceptance criteria
- [ ] no UI string in `src/ui` (outside tests and comments) contains `★ ☆ ▦ ▤ 📌 ⚠ ▶ ✓ ƒ ▾`; each became the matching `icons::` const (★ STAR, ☆ STAR, ▦ TABLE, ▤ LIST, 📌 PUSH_PIN, ⚠ WARNING, ▶ PLAY, ✓ CHECK, ƒ FUNCTION, ▾ CARET_DOWN)
- [ ] the close mark of tabs uses `icons::X`, Export and Copy buttons show `icons::EXPORT` / `icons::COPY` before their label
- [ ] existing tests that compared a glyph string compare against the icon const instead; the test count is unchanged

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Q-03 review — test-coverage, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (624 passed). No `#[test]` added/removed (count unchanged). No banned glyph left in `src/ui` outside comments and test data (`grid.rs:285` test data, `panels.rs:206,243` comments).

Findings:

- src/ui/explorer.rs:384,471,318,501 — no test covers the explorer star: `object_label` (star + name for starred rows/branches), the `★ Favorites` header, the `Favorite` context-menu entry. Before and after the card nothing asserts the star glyph is drawn there, so dropping `icons::STAR` (or the label job) from the tree stays green. AC1 says ★→STAR, and this is the largest rewrite (LayoutJob). Add one drawn-text test of a starred row/header, or assert the star segment colour.
- src/ui/app/tests/export.rs:125 — only Export is found by `menu_label(icons::EXPORT, EXPORT)`; the Copy menu button (`show_result_menus`) has no positive test (plan.rs:491 only asserts absence). AC2 "Copy buttons show `icons::COPY` before label" for the results menu can regress unseen. Add a test that the copy menu is drawn with `menu_label(icons::COPY, COPY)`.
- src/ui/app/tests/export.rs:125, plan.rs:487,491 — tests build the expected label with production `menu_label`, so they restate the implementation: a wrong order/caret (e.g. caret before word, missing `CARET_DOWN`) passes. Assert a literal, e.g. `format!("{} Export {}", icons::EXPORT, icons::CARET_DOWN)`, or test `menu_label` once.
- src/ui/app/tests/tabs.rs:574 — close of a pinned tab is found by `icons::X`; also matches any other X button, and the tab-close in `ui/tabs.rs:706` only checks `X` is drawn, not that it is the close of each tab. Weak but passes AC "close mark uses icons::X". Minor.
- src/ui/cell_view.rs:445 — cell viewer button compared with `format!("{} {COPY}", icons::COPY)`, fine; no issue.
- src/ui/history.rs:118-122 / settings.rs:109 — star colour/weak split is covered (panels.rs colour test, settings count test). OK.



