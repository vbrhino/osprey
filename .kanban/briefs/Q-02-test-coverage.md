# Review brief Q-02 — facet: test-coverage

You review ONE facet of card Q-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a calmer, friendlier dark look with real icons, so that the app is pleasant for daily work.

## Scope

- new `src/ui/icons.rs`, new `src/ui/theme.rs`, `src/ui/mod.rs` declarations
- `src/ui/app.rs`: `theme::install(&cc.egui_ctx)` in `App::new` (one line)

## Out of scope

- replacing the glyphs in the existing UI (Q-03)
- the connection bar (Q-06)

## Acceptance criteria

- [ ] `fonts()` registers `assets/fonts/Inter-Regular.ttf` as the first proportional font, `JetBrainsMono-Regular.ttf` as the first monospace font, and `Phosphor.ttf` as a fallback in both (via `include_bytes!`)
- [ ] a test fails when any `icons::ALL` glyph is not covered by the fonts of `fonts()` (check the font data, e.g. by laying out each icon in a `Context` set to `fonts()` and asserting no replacement glyph)
- [ ] `apply_style`: dark visuals with panel fill near `#1e2026`, window fill near `#24272e`, extreme background near `#16181d`, 6 px corner radius on widgets and windows, item spacing at least 8×6, selection in the accent blue `#3d7eff` at reduced alpha
- [ ] `pill(ui, text, color)` draws rounded (full radius) with a fill of `color` at ~35 % alpha over the panel, a 1 px stroke of `color`, and text that is light on dark colours
- [ ] icons in `ALL`: STAR, PUSH_PIN, EXPORT, COPY, WARNING, DATABASE, TABLE, EYE, PLAY, STOP, FUNNEL, SORT_ASCENDING, SORT_DESCENDING, CARET_UP, CARET_DOWN, CARET_RIGHT, PLUGS, PLUGS_CONNECTED, LOCK, GEAR, KEY, FOLDER, CODE, X, PLUS, SPARKLE, ARROW_CLOCKWISE, MAGNIFYING_GLASS, TERMINAL_WINDOW, FLOW_ARROW, CHECK, HARD_DRIVES, CLOCK_COUNTER_CLOCKWISE, TRASH, PENCIL_SIMPLE, FUNCTION, LIST


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
