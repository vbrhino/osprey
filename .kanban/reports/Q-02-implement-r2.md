# Q-02 — implement report (r2)

Commit `9ef6c1c` on `Q-02` (not pushed). Test-only rework: the diff (`dc7d11e..9ef6c1c`) touches only the
`#[cfg(test)] mod tests` blocks of `src/ui/theme.rs` and `src/ui/icons.rs`. No production code changed.

## Findings → fix

| Finding | Fix |
| --- | --- |
| Only a dark pill colour tested; the dark-text branch never runs | `pill_text_goes_dark_when_the_pill_reads_light`: yellow `#e6d200` on a light panel (`#f2f2f2`) asserts `luminance(text) < 0.5`. `pill_frame` now takes the panel colour, so both branches of `pill_text_color` are driven through `pill`. |
| No test that every named const is in `ALL` | `all_holds_every_icon_const`: `ALL.len() == 37` (the criterion's icon count). A const left out of `ALL` — and therefore never glyph-checked — now fails. |
| `has_glyph` asks the whole chain, egui's defaults can mask a wrong codepoint | `every_icon_glyph_is_in_phosphor`: takes `fonts()` and reduces each family chain to `["phosphor"]`, so every `icons::ALL` char must be carried by Phosphor itself. |
| `install` untested (theme, style target, one copy of each font) | `install_paints_the_dark_theme_and_leaves_one_copy_of_each_font`: installs twice, runs a frame whose `RawInput` carries `system_theme: Light`, then asserts `ctx.theme() == Dark`, `ctx.global_style().visuals.panel_fill == #1e2026` and exactly one `"inter"` in the Proportional chain. |
| Selection alpha restates the constant; `button_padding`/fills unchecked | Left as is — the reviewer called it low value, not a defect. The exact `#3d7eff` at alpha 115 pins "reduced alpha" and the documented colour. |

## Mutation checks (each new test fails only under its own bug)

- `pill_text_color` always `LIGHT_TEXT`, or threshold flipped → the light-pill test fails.
- `STAR` set to `√` (U+221A, carried by Inter) → the Phosphor test fails; it passed with the r1 chain-wide check.
- `phosphor` not registered in `font_data`, or appended instead of prepended → Phosphor test and order test fail.
- `set_theme(Dark)` removed, or `style_mut_of(Dark)` → `Light` → the install test fails (the light OS preference makes the light style active).
- `STAR,` dropped from `ALL` → the count test fails.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `619 passed; 0 failed; 4 ignored` (lib, +3 tests since r1), `2 passed` (integration), examples compile. No `#[allow(..)]`, no `unwrap`/`expect` outside tests, `Cargo.toml` untouched.

## Left open

- `ALL.len() == 37` pins the count, not the names: a 38th const added without adding it to `ALL` still slips through. Closing that by construction needs a macro that emits both the consts and `ALL`; the reviewer offered it as the alternative. Say the word and I'll do it.
- The light-text/dark-text rule follows the tint blended over `panel_fill`, so an amber `tst` pill on the dark panel keeps light text (better contrast than dark text on a 35 % tint). The reviewer's suggested "yellow ⇒ dark text" only holds on a light panel, which is how the case is now written.
- Still no eyeballed screenshot; the look is only covered by these unit tests. Glyph replacement in the existing UI remains Q-03.

KANBAN-DONE Q-02
