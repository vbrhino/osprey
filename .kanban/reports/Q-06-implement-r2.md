# Q-06 — implement report (r2)

Branch `Q-06`, commit `05360a8` — "Q-06: pin the pill colour, the panel fill and every
non-production environment; borrow instead of clone in the bar". Not pushed. Round 1 verdicts:
architecture accept, code-guidelines accept, test-coverage **rework**.

## Changed files

| File | What |
|---|---|
| `src/ui/app/view.rs` | bar borrows instead of cloning; `CHIP_RADIUS` const; `ui.label(icons::LOCK)` |
| `src/ui/app/tests/mod.rs` | `rects` now returns `egui::epaint::RectShape` (fill + stroke + geometry); `environment_color` imported again |
| `src/ui/app/tests/connection.rs` | pill-colour test added; production-line test widened; weak-text test trimmed |

## Findings addressed

| Finding (seat) | What I did |
|---|---|
| `self.connected.clone()` per frame (architecture, code-guidelines) | `let connected = self.connected.as_ref();` — the borrows end with the frame, before `toggle_confirm_writes`/`send` |
| `database` allocated a `String` per frame (code-guidelines) | `.map(\|context\| context.database.as_str())`, `ui.label(database)` |
| `RichText::new(icons::LOCK)` for nothing (code-guidelines) | `ui.label(icons::LOCK)` |
| bare `6_u8` corner radius (code-guidelines) | `const CHIP_RADIUS: u8 = 6;` |
| pill colour never asserted; custom `profile.color` untested on the bar (test-coverage) | new `the_bar_pills_the_environment_in_the_profile_colour`: an Acceptance profile with `color = Some([0x12,0x34,0x56])`; asserts that colour differs from `environment_color(Acceptance)` and that a rect stroked in it — the pill — is drawn |
| production line only negative-checked on Test (test-coverage) | loop over `Environment::ALL` except Production, all with the same custom colour, asserting no rect filled in `profile_color` |
| production line in the profile's colour, not the environment's (test-coverage) | the production profile now carries a custom `color`; the line is filtered on `profile_color(&prod)`, so an `environment_color` line fails |
| "the bar uses the normal panel fill" untested (test-coverage) | `only_a_production_profile_lines_the_bar_in_its_colour` asserts the bar's own rect is filled with `panel_fill` before it looks for the line |
| strong-text assertion restates `.strong()` (test-coverage) | dropped; `the_bar_shows_the_server_line_in_weak_text` now only pins the weak server line |

## Finding not acted on, with evidence

Test-coverage: "the confirm-writes toggle on the bar has no test". It does, and it predates this
card — `src/ui/app/tests/gate.rs:379`
`the_bar_shows_and_toggles_confirm_writes_for_the_current_database`:

- no database known → no `Confirm writes` label on the bar
- after `ContextChanged` → `Confirm writes: off`
- click → `store.confirm_writes(key) == Some(true)` **and** the bar reads `Confirm writes: on`
- second click → `Some(false)` (so an inverted `writes_confirmed` fails)

and `src/ui/app/tests/gate.rs:272` `a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is`
covers a store that refuses the write. Both pass against the restructured condition (`has_database
&&` → `if let Some(database)`). Adding the same assertions in `tests/connection.rs` would be a
second test for the same bug, which the standards forbid.

## Tests

`src/ui/app/tests/connection.rs`:

- new `the_bar_pills_the_environment_in_the_profile_colour`
- `only_a_production_profile_lines_the_bar_in_its_colour` — panel fill, one 2 px line in the
  profile's own colour along the bottom of the whole bar, and no line for local/dev/tst/acc
- `the_bar_shows_the_server_line_in_weak_text` — trimmed to the weak server line

Mutation-checked each new pin, then reverted: pill in the environment colour → pill test fails;
bar filled with the profile colour → line test fails; line for every environment but local → line
test fails; line in `environment_color` instead of `profile_color` → line test fails.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy finished with `-D warnings` and no output; `cargo test -q` 669 passed, 0 failed,
5 ignored (unit), 43 ignored (`tests/live.rs`), 2 passed (integration). No connection made to port
1433.

## Left open

- `db ▾` selector in the bar: Q-17. The bar shows the database as text.
- The bar still hangs off the single `connected` profile / `session`; per-link bars come with the
  connections tree (Q-13/Q-16).
- No headless visual check of the bar; colours and geometry are pinned by the tests above.

KANBAN-DONE Q-06
