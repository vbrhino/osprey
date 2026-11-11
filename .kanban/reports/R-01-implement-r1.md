# R-01 implement r1

## Changed (src/ui/theme.rs, uncommitted)
- `fonts()`: Phosphor first, then Inter / JetBrains Mono, in both families.
- Tests: `each_family_leads_with_...` replaced by `each_icon_glyph_is_drawn_from_phosphor` (reads `Fonts::characters`, first covering face must be Phosphor) and `text_lays_out_in_the_body_font` ("Run" laid out equals body-font-alone layout).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: clippy green; tests 851 pass, 1 FAIL (`text_lays_out_in_the_body_font`).

## Why blocked
Brief premise is false: Phosphor.ttf is not private-use only. Its cmap covers ASCII lowercase and space (ligature font). `characters(Proportional)` gives 'u','n','a',' ' -> ["phosphor","inter",...]; only 'R' falls to Inter. With Phosphor first, "Run" lays out as R + zero-width u, n. So all lowercase text would vanish. Phosphor-first cannot ship.

## Options (need decision; outside "only theme.rs")
- Subset `assets/fonts/Phosphor.ttf` to the private-use range (asset change).
- Draw icons via a dedicated `FontFamily::Name("phosphor")` (touches icons.rs and call sites).
- Strip non-PUA cmap entries from the embedded bytes at runtime (hacky, theme.rs only).

Nothing committed: the tree would break text.

KANBAN-BLOCKED R-01
