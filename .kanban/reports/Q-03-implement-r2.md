# Q-03 — implement report (round 2)

Branch `kanban/Q-03`, commit `d6d6cf0` — "Q-03: tests: the tree star, the copy menu, the menu labels
as literals". Round 1 (`a02ccb6`) stands; this round is test-only: 4 files, all `#[cfg(test)]` code.
Architecture and code-guidelines accepted r1; the rework came from test-coverage.

## Findings → fix

| Finding (test-coverage r1) | Fix |
| --- | --- |
| Nothing asserted the explorer star: dropping `icons::STAR` from the row label or the `★ Favorites` header stayed green | new `panels.rs::a_starred_table_shows_its_star_in_the_tree` — connects, answers `Explore(Databases)` with `Sales`, stars `dbo.Invoice`, clicks the database header then the `★ Favorites` header, and asserts the row is drawn as one label `icons::STAR` + `Invoice` (the `LayoutJob`'s galley text; the 4 px gap is layout, not text). |
| The Copy menu button had no positive test (only absence over a plan) | new `export.rs::the_copy_menu_is_drawn_with_its_icon_and_a_click_copies_the_format` — finds the menu by its icon label, opens it, asserts every `Format::ALL` entry, then clicks CSV and asserts the clipboard text equals `copy_of(app, Csv)`. |
| Tests built the expected menu label with production `menu_label`, so a wrong order or a missing caret passed | tests no longer import `menu_label`; they spell the label out (`export_menu_label` / `copy_menu_label` in `export.rs`, inline in `plan.rs`): `icons::EXPORT` + `Export` + `icons::CARET_DOWN`. |
| Tab strip only checked that *an* `icons::X` was drawn | `tabs.rs::show_bar_draws_every_tab_with_its_close_button` now asserts exactly two close marks for two tabs. |

Not taken: `Cow` for `UNSTAR.to_owned()` (code-guidelines: "negligible"), shrinking `object_label`
(architecture: "reduce it **if the overseer wants** a strict scope" — it is now covered by the tree
test above).

## Mutation checks (each test fails only under its own bug)

- star dropped from `object_label` → tree test fails (row drawn as `Invoice` alone).
- star dropped from the `★ Favorites` header → tree test fails (header not found).
- `icons::COPY` dropped from the copy menu button → copy-menu test fails.
- `menu_label` caret moved before the word → export-menu test fails (it passed when the test built
  the expectation with `menu_label`).
- close mark drawn for one tab only → tab-strip count fails.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green with `~/.cargo/bin/cargo`: clippy `Finished`, no warnings; lib `626 passed; 0 failed;
4 ignored`; `tests/live.rs` 43 ignored; 2 passed (examples/integration). No `#[allow(..)]`, no
`unwrap()`/`expect()` outside tests, `Cargo.toml` untouched, only `src/ui/**` touched.

## Left open

- **Test count**: AC3 says "the test count is unchanged"; this round adds 2 tests (628 → 630 in
  `src`) because the test-coverage facet returned *rework* and asked for exactly these two. No test
  was removed or weakened; the tab-strip and history-star assertions were strengthened in place.
  Q-02 r2 set the same precedent (+3 tests, accepted).
- `src/ui/grid.rs:285` `"héllo ✓"` and the `★` in two `panels.rs` comments remain — test data and
  prose, out of scope per the card.
- Still no eyeballed screenshot: the icons' rendering is only covered by these drawn-text tests.

KANBAN-DONE Q-03
