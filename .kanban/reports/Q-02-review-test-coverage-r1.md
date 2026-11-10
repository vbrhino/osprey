# Q-02 review — test-coverage (r1)

`cargo test -q`: 616 passed, 0 failed.

Findings:

- src/ui/theme.rs:218 (`pill_tints_a_full_round_frame_and_keeps_the_text_light`) — only a dark colour (red) is tested. The "dark text on light pill" branch of `pill_text_color` is never run. A flipped threshold, or one that always returns `LIGHT_TEXT`, passes. Criterion: "text that is light on dark colours". Add a case with a light colour (e.g. yellow) asserting `luminance(text) < 0.5`.
- src/ui/icons.rs:116 (`all_holds_distinct_single_phosphor_glyphs`) — no test checks that every named const is in `ALL`. A const left out of `ALL` is never glyph-checked by `every_icon_glyph_survives_both_families`, so a wrong codepoint can ship unnoticed. The test covers only what is already in `ALL` (distinct, single char, PUA range). Add a count/membership assertion against the 37 criterion icons, or a macro that builds both the consts and `ALL`.
- src/ui/theme.rs:164 (`every_icon_glyph_survives_both_families`) — `has_glyph` asks the whole family chain. If a wrong codepoint happens to fall in egui's default fonts (Ubuntu-Light, emoji-icon-font) it passes without Phosphor carrying it. Weak, but the criterion asks for the check against `fonts()`. Remove the default fonts from the chain in the test, or check Phosphor's glyph coverage directly.
- src/ui/theme.rs:112 (`install`) — "calling it twice leaves one copy of each" is documented but untested. The `chain.insert(0, ..)` in `fonts()` is also non-idempotent if it were ever applied to an existing definition. `install` itself (theme set to Dark, style applied through `style_mut_of`) has no test. A regression that swaps `style_mut_of(Dark)` for the light theme's style leaves a light UI, and no test would catch it. Add one: `install(&ctx)`, then assert `ctx.style_of(Theme::Dark).visuals.panel_fill == PANEL` and `ctx.theme() == Dark`.
- src/ui/theme.rs:195 (`apply_style_paints_the_dark_surfaces`) — the selection alpha test hard-codes 115. It does not check "reduced alpha" (`< 255`). That is acceptable, but the test restates the constant. `button_padding`, widget fills and `selection.stroke` are unchecked. This is low value and not a defect.

Not findings: `app.rs` `theme::install` call (one-line UI wiring, exempt). The font order test is sound (it catches append vs prepend). The pill frame test checks fill, stroke, full radius and the text shape.

VERDICT: rework

KANBAN-DONE Q-02
