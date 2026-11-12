# U-04 review — code-guidelines r1

fmt, clippy `-D warnings`, tests: all clean.

- src/ui/app/view.rs:137,139,145 — magic literals `18.0` (font), `24.0` (icon offset), `28.0` (caret gap) inline in `show_strip` — name them as consts next to `STRIP_WIDTH` so the layout of the strip is tunable in one place.
- src/ui/app/view.rs:111-155 — `show_strip` grew to ~45 lines mixing hit-testing, a11y info, hover paint and glyph layout; the a11y-labelled button duplicates `theme::icon_button`/`icon_label` (theme.rs:163-177). Extract a `theme` helper (e.g. a full-rect clickable named strip) or split paint from interact. Minor; taste.
- src/ui/app/view.rs:137-152 — `font.clone()` for the first call is avoidable by ordering (clone only once, move into the last call); trivial, `FontId` is cheap. No action needed beyond tidying.
- src/ui/app/view.rs:135 — fixed pixel offsets (24/28) assume top-aligned glyphs; fine for the spec, but not tied to `STRIP_WIDTH`/font size.
- src/ui/app/tests/layout.rs:350 — `900.0 - 14.0` repeats window width and strip half-width as literals; derive from `STRIP_WIDTH`/harness width.

No dead code, no `#[allow]`, no needless allocations, borrows used correctly.

VERDICT: accept

KANBAN-DONE U-04
