# Q-03 — implement report (round 1)

Branch `kanban/Q-03`, commit `a02ccb6` — "Q-03: draw every UI symbol as a Phosphor icon".
Only `src/ui/**/*.rs` touched (14 files).

## What changed

| File | Change |
|---|---|
| `src/ui/explorer.rs` | `★ Favorites` header → `icons::STAR` + `Favorites`; `★ Favorite` menu entry → `icons::STAR` + `Favorite`; `Copy name` → `icons::COPY` + `Copy name`; `object_label` now builds a `LayoutJob`: star in `ui.visuals().selection.stroke.color`, name in `visuals().text_color()`, font taken from the caller (`TextStyle::Button` for a header, `Body` for a row) so a starred row lays out like an unstarred one. `STAR_GAP` = air between star and name. |
| `src/ui/history.rs` | `STARRED`/`UNSTARRED` (`★`/`☆`) dropped: one `icons::STAR` button, accent colour when starred, `RichText::weak()` when not. |
| `src/ui/settings.rs` | `DEFAULT_STAR` (`★`) dropped → `icons::STAR` in the accent colour. |
| `src/ui/plan_view.rs` | `WARNING` (`⚠`) const dropped → `icons::WARNING`. |
| `src/ui/palette.rs` | kind glyphs `▦ ▤ ▶ ƒ` → `icons::TABLE / LIST / PLAY / FUNCTION`. |
| `src/ui/tabs.rs` | tab close mark `CLOSE` (`×`) dropped → `icons::X`. |
| `src/ui/app/view.rs` | `PIN` (`📌`) → `icons::PUSH_PIN`, `UNPIN` (`×`) → `icons::X` (pinned-set label and both buttons). |
| `src/ui/app/export.rs` | `EXPORT`/`COPY` consts are now the words `Export`/`Copy`; new `menu_label(icon, word)` draws `icons::EXPORT`/`icons::COPY` before the word and `icons::CARET_DOWN` after it. |
| `src/ui/cell_view.rs` | Copy button shows `icons::COPY` before `Copy`. |
| tests (`app/tests/{catalog,export,panels,plan,tabs}.rs`, `palette.rs`, `plan_view.rs`, `settings.rs`, `cell_view.rs`, `tabs.rs`) | glyph strings compared against the `icons::` consts (or the composed label); imports of the dropped consts replaced by `crate::ui::icons`. |

Test count unchanged: 628 `#[test]` in `src` before and after (624 passed, 4 ignored).

`panels.rs::starring_or_deleting_a_history_entry_writes_the_store_and_redraws_the_list` was
strengthened instead of only renamed: every row now draws a star, so it asserts the two rows'
stars are drawn in **different** colours (via the existing `colored` helper). Mutation check:
forcing the star to `.weak()` for both states makes that test fail; the tree was restored after.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`): clippy `Finished ... in 3.00 s` with no warnings, tests
`624 passed; 0 failed; 4 ignored` (lib), `43 ignored` (tests/live.rs), `2 passed` (doc/examples).
No `#[allow(..)]`, no `unwrap()`/`expect()` outside tests, `Cargo.toml` untouched.

## Remaining glyphs (deliberate)

- `src/ui/grid.rs:285` `"héllo ✓"` — test data, out of scope per the card.
- comments in `src/ui/app/tests/panels.rs` (lines 206, 243) still say `★` — prose in tests, allowed.

## Left open

- Nothing functional. Two judgement calls a reviewer may want to revisit:
  - the explorer's context-menu entry `Copy name` also got `icons::COPY` (the card's grep listed
    `"Copy`; only the Export/Copy/cell-view buttons were strictly required);
  - unstarred explorer rows still show **no** star (the brief's "STAR in weak text" rule is applied
    where both states exist: history rows and the settings default marker), so the tree does not
    grow a star on every object.

KANBAN-DONE Q-03
