# Q-02 review — test-coverage (r2)

`cargo test -q`: 619 passed, 0 failed. Re-review of commit 9ef6c1c against the r1 findings.

- Dark text on a light pill: fixed. `pill_text_goes_dark_when_the_pill_reads_light` (theme.rs) draws yellow on a light panel and asserts dark text, so a flipped threshold now fails.
- Icon const missing from `ALL`: fixed. `all_holds_every_icon_const` pins `ALL.len() == 37`. Together with the distinctness test, a dropped or duplicated const fails.
- Glyph coverage via default fonts: fixed. `every_icon_glyph_is_in_phosphor` cuts both family chains to Phosphor alone before checking each glyph.
- `install` untested: fixed. `install_paints_the_dark_theme_and_leaves_one_copy_of_each_font` runs under a light system theme, installs twice, then checks the theme is Dark, the panel fill, and one `inter` entry in the chain.
- Style trivia (r1, not a defect): left as is, acceptable.

No new defect from the fixes. The test helpers (`screen`, `pill_frame`, `drawn_text`) are correct.

VERDICT: accept

KANBAN-DONE Q-02
