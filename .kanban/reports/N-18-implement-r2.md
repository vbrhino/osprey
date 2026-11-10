# N-18 implement — r2

Branch `kanban/N-18`, commit `901bf4e` (on top of r1 `3bd2620`). Only `src/ui/history.rs` touched
(+32/−18).

## Findings fixed

| Finding | Fix |
|---|---|
| architecture — star glyphs inverted (favorite showed `☆`) | `STAR`/`UNSTAR` → `STARRED` = `★` / `UNSTARRED` = `☆`; the row now shows `if favorite { STARRED } else { UNSTARRED }`, same convention as `ui/explorer.rs` and the architecture window layout. Toggle still sends the opposite star: `SetFavorite { id, favorite: !favorite }`. |
| code-guidelines — `on_hover_text` copies the full SQL of every row every frame | `.on_hover_ui(\|ui\| { ui.set_max_width(HOVER_WIDTH); ui.label(&row.entry.sql); })` — nothing built while nothing is hovered. New const `HOVER_WIDTH: f32 = 400.0` so a whole script wraps in the card instead of running off screen. |
| code-guidelines — `///` group comment attached to `MINUTE_MS` only | plain `//` group comment over the four time consts. |
| code-guidelines — hand-written `Default` next to `new()` | `#[derive(Default)]` on `HistoryPanel`, `new()` → `Self::default()`, `impl Default` removed. `Default` stays (clippy `new_without_default`). |
| code-guidelines (note) — `preview` built a `Vec` + intermediate `String` | single pass: push each `split_whitespace()` word into one `String` with a space between words; the char cut is unchanged. |
| test-coverage (non-blocking) — `long ago` fallback untested | `relative_time_dates_a_timestamp_chrono_cannot_hold`: `relative_time(0, i64::MIN) == "long ago"`; catches a regression to `unwrap()`/`expect()` that would panic the panel every frame on one corrupt row. |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `198 passed; 0 failed; 3 ignored` (the 3 ignored are the
pre-existing live-target tests), plus the integration/example runs. `cargo test -q --lib ui::history`
→ 5 tests. No `#[allow(..)]`, no `unwrap()`/`expect()` outside tests, `Cargo.toml` untouched.

## Also checked, not committed

Throwaway headless probes (`egui::Context::run_ui` + `CentralPanel` + synthetic pointer events, no new
dependency), run against the r2 code and then removed: a starred row draws `★` and clicking it gives
`SetFavorite { id: 7, favorite: false }`; an unstarred row draws `☆`; click → `Load(sql)`, second click
→ `Run(sql)`; right-click → menu with `Delete` → `Delete(7)`; typed `sel` → `FilterChanged` with
`filter() == "sel"`; empty panel draws `filter queries` + `No queries yet on this database`; preview,
`just now` and `2×` all on the row.

The hover card itself cannot be observed in that harness: a control with a plain
`ui.label(..).on_hover_text(..)` never renders its tooltip either (headless frames carry no hover
delay), so the absence of the card in the probe is a harness limit, not a change in behaviour.

## Open

- Unchanged from r1: the click that starts a double click still emits `Load` one frame before the
  `Run` (egui gives no click delay); suppressing that is an app-side (N-20) decision.
- Wiring is N-20: `set_entries(store.history(key, panel.filter(), LIMIT)?)` on context and filter
  change, and a wall-clock `now_ms` per frame so the relative times move.
- `PREVIEW_CHARS = 60` and `HOVER_WIDTH = 400.0` are panel-width guesses; egui truncates/wraps on its
  own when the pane is narrower.

KANBAN-DONE N-18
