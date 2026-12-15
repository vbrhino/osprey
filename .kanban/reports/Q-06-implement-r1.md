# Q-06 — implement report (r1)

Branch `Q-06`, commit `44fe645` — "Q-06: connection bar with an environment pill, read-only chip
and a production line". Not pushed.

## Changed files

| File | What |
|---|---|
| `src/ui/app/view.rs` | `show_connection` redesigned; `read_only_chip` added; `profile_label` changed; `bar_text` removed; consts `SETTINGS` (now `icons::GEAR`), `READ_ONLY`, `PRODUCTION_LINE`, `BAR_MARGIN`, `CHIP_MARGIN_X/Y` |
| `src/ui/app/tests/mod.rs` | `fills` → `rects` (fill + geometry); imports: `bar_text` out, `READ_ONLY`, `icons`, `profile_color` in |
| `src/ui/app/tests/connection.rs` | bar tests rewritten for the new bar |

## The bar now

`egui::Frame` filled with `ui.visuals().panel_fill` (no coloured band), inner margin 8:

```
(pill: environment label, profile_color)  folder / name  database  [🔒 READ ONLY chip]
        Confirm writes: on|off                     …… server version (weak)  Disconnect  ⚙
```

- pill: `theme::pill(ui, profile.environment.label(), profile_color(profile))`
- chip: only on `profile.cfg.read_only` — `egui::Frame` (faint fill, 1 px stroke in the profile
  colour, 6 px corners) holding `icons::LOCK` and `READ ONLY`
- right group in `Layout::right_to_left`: GEAR settings button, Disconnect, server version in
  `RichText::weak()`
- database: `session.context.database`, shown when the server named one; the confirm-writes
  toggle rides along with it (still no toggle without a named database)
- production: after the frame, a 2 px `rect_filled` in `profile_color` along the bottom of the
  frame rect; no other environment draws anything
- `profile_label` no longer carries the environment (the pill does): `folder / name`, or `name`
  when the folder is empty
- `bar_text` is gone: the bar carries no fill colour, and pill contrast is already covered by
  `ui::theme`'s own tests

## Acceptance criteria

- [x] normal panel fill; pill, profile name, database, `READ ONLY` chip with LOCK, confirm-writes
  toggle, server version in weak text, Disconnect, GEAR settings button
- [x] production profile draws a 2 px line in its colour along the bottom of the bar; other
  environments do not
- [x] text helpers: `status_text` and `confirm_writes_label` unchanged (their tests untouched);
  `profile_label` and the chip text updated, and the tests that checked them now check the new
  text for the same bug (folder-less profile not drawn as ` / name`; badge absent when writable);
  `SETTINGS` is now the GEAR glyph, so the settings-button test needed no change; `bar_text` and
  its test removed with the behaviour

## Tests

Rewritten/added in `src/ui/app/tests/connection.rs`:

- `the_bar_names_the_connected_profile_and_its_read_only_state` — pill label `acc`, `clients /
  example`, chip text and LOCK glyph
- `a_writable_profile_without_a_folder_is_named_without_the_chip` — no chip/lock, server line,
  Disconnect and the GEAR button present
- `the_bar_names_the_database_its_queries_run_in` (new) — nothing named before `ContextChanged`,
  `reporting` after
- `the_bar_shows_the_server_line_in_weak_text` (new) — server line in `weak_text_color`, profile
  name in `strong_text_color`
- `only_a_production_profile_lines_the_bar_in_its_colour` (replaces the fill test) — exactly one
  rect in the profile colour, 2 px high, spanning the bar's bottom; a tst profile draws none
- removed `the_bar_is_filled_with_the_environment_colour_of_the_connected_profile` and
  `the_bar_text_stays_readable_on_every_environment_colour` (behaviour gone)

Mutation-checked each new/kept assertion by breaking the code (line never drawn, line always
drawn, pill removed, chip removed, database label removed): every mutation failed exactly one
test, then reverted.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile … -D warnings` with no warnings; `cargo test -q` 668 passed,
0 failed, 5 ignored (unit), 43 ignored (live tests, `tests/live.rs`), 2 passed (integration).
No server touched; nothing connected to port 1433.

## Left open

- Database selector (`db ▾`) in the bar is out of scope (Q-17); the bar shows the database as text.
- The bar still hangs off the single `connected` profile / `session`; per-link bars arrive with the
  connections tree (Q-13/Q-16).
- Visual check of the bar was not possible headless; geometry and colours are covered by the tests
  above.

KANBAN-DONE Q-06
