# Review brief Q-02 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
