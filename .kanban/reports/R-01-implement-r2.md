# R-01 — implement, round 2 — DONE

Commit `b6a2b9f R-01: icons render from Phosphor, not from Inter` on
`R-01` (worktree `/Users/rhino/Work/.worktrees/mssql-ui/R-01`, tree clean, not pushed).

## Changed

`src/ui/theme.rs` only (the card's boundary).

- `fonts()`: chain is now `["phosphor", <body>, …]` in both families — Phosphor first, then
  Inter (proportional) / JetBrains Mono (monospace), then egui's defaults.
- Doc lines of `PHOSPHOR` and `fonts()` rewritten to the new order.
- Tests:
  - `every_icon_glyph_is_in_phosphor` — kept unchanged.
  - `each_family_leads_with_its_body_font_then_phosphor` — replaced by
    `each_icon_glyph_is_drawn_from_phosphor`: for every glyph in `icons::ALL`, the first face
    of each family whose charmap covers the codepoint must be `phosphor`. Reads the charmaps
    through `egui::Context::fonts_mut(|f| f.characters(&family))` (`epaint`'s
    `FontsView::characters`, backed by the skrifa charmap of each installed face) — no new
    dependency, `Cargo.toml` untouched.
  - new `text_lays_out_in_the_body_font`: lays out `"Run"` with `fonts()` and compares
    `(chr, pos.x, advance_width, font_face_height)` per glyph with the same text laid out in a
    chain holding only the body font.
  - test helper `glyph_trace` for the layout comparison.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

fmt: no changes. clippy: clean, no warnings, no `#[allow(..)]`.
`cargo test -q`: **872 passed, 0 failed, 5 ignored** (unit) + 2 passed (bench_ingest example);
integration suites 43 and 16 ignored (live/UAT, as before).

## Evidence the new tests bite (mutation checks, both reverted afterwards)

- Order reverted to body-first: `each_icon_glyph_is_drawn_from_phosphor` fails at
  `'\u{e1de}' in Proportional — left: Some("inter"), right: Some("phosphor")`.
- `PHOSPHOR` pointed at the pre-subset upstream font (`git show HEAD^:assets/fonts/Phosphor.ttf`):
  `text_lays_out_in_the_body_font` fails — `u`/`n` come back as
  `(advance 0.0, face height 13.0)` from Phosphor instead of Inter's `7.69 / 15.72`.

## Asset check (read-only, no change)

Parsed `assets/fonts/Phosphor.ttf` cmap directly: 1512 mappings, **0 outside U+E000–U+F8FF**,
all 37 icon codepoints present. The steer's premise holds, so Phosphor-first is safe.

## Left open

- `src/ui/icons.rs:4` still says `theme::fonts` puts Phosphor "behind both font families" — now
  false. One-word doc fix, but outside this card's boundary ("only `src/ui/theme.rs`"), so it was
  not touched. Fold it into the next card that opens `icons.rs`, or approve the exception.
- Nothing else: no public signature changed, no dependency added, no other file touched.

KANBAN-DONE R-01
