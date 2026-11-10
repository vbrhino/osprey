# Q-02 — Theme: fonts, style, icons, pill

You implement card Q-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Create `src/ui/icons.rs` and `src/ui/theme.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`, and call `theme::install` in `App::new`.

## Constraints
- Codepoints come from the Phosphor *regular* set, as listed in
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-pop-phosphor-0.15.0/src/variants/codepoints.rs` (read it; do not add that crate).
  Example: `pub const STAR: &str = "\u{E46A}";`. Names exactly as in the acceptance list.
- Font bytes: `include_bytes!("../../assets/fonts/Inter-Regular.ttf")` etc. Font names in the definitions:
  `"inter"`, `"jetbrains-mono"`, `"phosphor"`. Keep egui's default fonts after ours as further fallbacks.
- `install` is idempotent and cheap to call once; never call it per frame.
- egui API source of truth: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/` (`FontDefinitions`, `FontData::from_static`, `Visuals`,
  `Style::spacing`, `CornerRadius`).

## Pointers
- `src/main.rs`, `src/ui/app.rs` (`App::new`).

## Boundaries
`src/ui/icons.rs`, `src/ui/theme.rs`, `src/ui/mod.rs`, one line in `src/ui/app.rs`.

## Acceptance criteria
- [ ] `fonts()` registers `assets/fonts/Inter-Regular.ttf` as the first proportional font, `JetBrainsMono-Regular.ttf` as the first monospace font, and `Phosphor.ttf` as a fallback in both (via `include_bytes!`)
- [ ] a test fails when any `icons::ALL` glyph is not covered by the fonts of `fonts()` (check the font data, e.g. by laying out each icon in a `Context` set to `fonts()` and asserting no replacement glyph)
- [ ] `apply_style`: dark visuals with panel fill near `#1e2026`, window fill near `#24272e`, extreme background near `#16181d`, 6 px corner radius on widgets and windows, item spacing at least 8×6, selection in the accent blue `#3d7eff` at reduced alpha
- [ ] `pill(ui, text, color)` draws rounded (full radius) with a fill of `color` at ~35 % alpha over the panel, a 1 px stroke of `color`, and text that is light on dark colours
- [ ] icons in `ALL`: STAR, PUSH_PIN, EXPORT, COPY, WARNING, DATABASE, TABLE, EYE, PLAY, STOP, FUNNEL, SORT_ASCENDING, SORT_DESCENDING, CARET_UP, CARET_DOWN, CARET_RIGHT, PLUGS, PLUGS_CONNECTED, LOCK, GEAR, KEY, FOLDER, CODE, X, PLUS, SPARKLE, ARROW_CLOCKWISE, MAGNIFYING_GLASS, TERMINAL_WINDOW, FLOW_ARROW, CHECK, HARD_DRIVES, CLOCK_COUNTER_CLOCKWISE, TRASH, PENCIL_SIMPLE, FUNCTION, LIST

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
# Q-02 review — test-coverage (r1)

`cargo test -q`: 616 passed, 0 failed.

Findings:

- src/ui/theme.rs:218 (`pill_tints_a_full_round_frame_and_keeps_the_text_light`) — only a dark colour (red) is tested. The "dark text on light pill" branch of `pill_text_color` is never run. A flipped threshold, or one that always returns `LIGHT_TEXT`, passes. Criterion: "text that is light on dark colours". Add a case with a light colour (e.g. yellow) asserting `luminance(text) < 0.5`.
- src/ui/icons.rs:116 (`all_holds_distinct_single_phosphor_glyphs`) — no test checks that every named const is in `ALL`. A const left out of `ALL` is never glyph-checked by `every_icon_glyph_survives_both_families`, so a wrong codepoint can ship unnoticed. The test covers only what is already in `ALL` (distinct, single char, PUA range). Add a count/membership assertion against the 37 criterion icons, or a macro that builds both the consts and `ALL`.
- src/ui/theme.rs:164 (`every_icon_glyph_survives_both_families`) — `has_glyph` asks the whole family chain. If a wrong codepoint happens to fall in egui's default fonts (Ubuntu-Light, emoji-icon-font) it passes without Phosphor carrying it. Weak, but the criterion asks for the check against `fonts()`. Remove the default fonts from the chain in the test, or check Phosphor's glyph coverage directly.
- src/ui/theme.rs:112 (`install`) — "calling it twice leaves one copy of each" is documented but untested. The `chain.insert(0, ..)` in `fonts()` is also non-idempotent if it were ever applied to an existing definition. `install` itself (theme set to Dark, style applied through `style_mut_of`) has no test. A regression that swaps `style_mut_of(Dark)` for the light theme's style leaves a light UI, and no test would catch it. Add one: `install(&ctx)`, then assert `ctx.style_of(Theme::Dark).visuals.panel_fill == PANEL` and `ctx.theme() == Dark`.
- src/ui/theme.rs:195 (`apply_style_paints_the_dark_surfaces`) — the selection alpha test hard-codes 115. It does not check "reduced alpha" (`< 255`). That is acceptable, but the test restates the constant. `button_padding`, widget fills and `selection.stroke` are unchecked. This is low value and not a defect.

Not findings: `app.rs` `theme::install` call (one-line UI wiring, exempt). The font order test is sound (it catches append vs prepend). The pill frame test checks fill, stroke, full radius and the text shape.




