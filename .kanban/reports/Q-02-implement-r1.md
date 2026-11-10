# Q-02 — implement report (r1)

Commit `dc7d11e` on `Q-02` (not pushed).

## Changed

| File | What |
| --- | --- |
| `src/ui/icons.rs` (new) | 37 Phosphor *regular* codepoint consts with the names from the acceptance list, plus `ALL`. Every codepoint copied from `egui-pop-phosphor-0.15.0/src/variants/codepoints.rs` (crate not added). |
| `src/ui/theme.rs` (new) | `fonts()`, `apply_style()`, `install()`, `pill()`, private `pill_text_color`/`luminance`. |
| `src/ui/mod.rs` | `pub mod icons;`, `pub mod theme;` |
| `src/ui/app.rs` | `use crate::ui::theme;` + `theme::install(&cc.egui_ctx);` as the first line of `App::new`. |

## How it meets the criteria

- `fonts()`: `FontDefinitions::default()` + `include_bytes!` of `Inter-Regular.ttf` (`"inter"`), `JetBrainsMono-Regular.ttf` (`"jetbrains-mono"`), `Phosphor.ttf` (`"phosphor"`). Each family becomes `[body, phosphor, …egui defaults]`, so egui's own fonts stay as further fallbacks.
- Glyph test: `every_icon_glyph_survives_both_families` puts `fonts()` on a `Context`, runs one pass, and asserts `Fonts::has_glyph` for every `icons::ALL` char in both `Proportional` and `Monospace`. `has_glyph` is false when the charmap only yields `.notdef`, so a missing glyph fails the test (verified by mutation: dropping the `phosphor` insert fails it).
- `apply_style`: `panel_fill #1e2026`, `window_fill #24272e`, `extreme_bg_color`/`code_bg_color #16181d`, `faint_bg_color #22252c`, edges `#3a3f4a`, buttons `#2b2f38` / hover `#363b47`, text `#c9ced8`; `CornerRadius::same(6)` on window, menu and all five widget states; `item_spacing (8, 6)`, `button_padding (10, 4)`; `selection.bg_fill = #3d7eff` at alpha 115/255 (45 %).
- `pill`: full radius (`height/2`), fill `color` at alpha 89/255 (~35 %) painted over the panel, `Stroke::new(1.0, color)`, text colour chosen from the luminance of the tint over `panel_fill` — light on dark pills, dark only on a light pill.
- Icons: all 37 names present, codepoints diff-checked against the Phosphor table (0 mismatches).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished` with no warnings, `616 passed; 0 failed; 4 ignored` (lib), `2 passed` (integration), examples compile. No `#[allow(..)]`, no new dependency, `Cargo.toml` untouched.

## Left open

- Nothing on the card. The existing UI still uses its old text glyphs (`▲`, `×`, …); replacing them with `icons::*` is Q-03.
- `install` also pins the theme to `Theme::Dark` and applies the style to the dark style only; a light theme is left as egui's. Say so if the app should follow the OS theme.
- Look itself is unverified by eye — no screenshot was taken; the checks are the unit tests above.

KANBAN-DONE Q-02
