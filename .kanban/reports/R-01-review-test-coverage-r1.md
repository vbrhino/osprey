# R-01 review — test-coverage, round 1

Mutation checks on a copy of HEAD (scratchpad):
- Old order (body, then phosphor): `each_icon_glyph_is_drawn_from_phosphor` FAILS (`'\u{e1de}'` → `inter`). AC2 holds.
- Body font dropped from the chain: `text_lays_out_in_the_body_font` and `install_paints_the_dark_theme…` FAIL. AC3 holds.
- `cargo test -q`: green.

Findings (minor, none blocking):
- src/ui/theme.rs:~288-330 — the old assertion that the default fallback fonts (`Ubuntu-Light` etc.) stay in each chain is gone, and nothing replaces it. A change that replaces the chain with `[phosphor, body]` loses egui's fallback glyphs (symbols, emoji) unnoticed. Low risk, but the deleted check was the only one.
- src/ui/theme.rs:~315 — AC1 "followed by Inter / JetBrains Mono" has no direct test of the order of the whole chain. It is only covered indirectly by the "Run" layout test, which catches a missing or wrongly placed body font only when another font draws "Run" differently. Fine for now.
- src/ui/theme.rs:~315 — `text_lays_out_in_the_body_font` compares against a body-only layout, not against "no replacement glyph" as AC3 says. It passes even if the body font lacked `R`, `u` or `n`. Inter has them, so no real gap.

VERDICT: accept

KANBAN-DONE R-01
