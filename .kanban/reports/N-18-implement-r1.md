# N-18 implement — r1

Branch `kanban/N-18`, commit `3bd2620` "N-18: History panel: query log of the current database".

## Changed

- `src/ui/history.rs` (only file, +252): `HistoryAction`, `HistoryPanel` (`new`/`filter`/`set_entries`/`show`),
  `preview`, `relative_time` — the exact public signatures of `.kanban/architecture.md`, plus the
  `Default` impl `new_without_default` needs. Private: `Row { entry, preview }` (preview computed in
  `set_entries`, kept next to the entry, never per frame), `show_row`, consts
  (`PREVIEW_CHARS` 60, `FILTER_HINT`, `EMPTY`, `STAR`/`UNSTAR`, `DELETE`, `MINUTE/HOUR/DAY/WEEK_MS`).
- `preview`: `split_whitespace().join(" ")` (collapses every whitespace run incl. newlines, trims), then
  `chars().take(max_chars)` + `…` only when a character is left over — characters, not bytes.
- `relative_time`: `now_ms.saturating_sub(then_ms)` ladder, `< 1 min`/`< 1 h`/`< 24 h`/`< 7 d`, else
  `chrono::DateTime::from_timestamp_millis(then_ms).format("%Y-%m-%d")` (UTC). A negative difference
  falls into `just now`; a timestamp outside chrono's range reads `long ago` (no unwrap).
- `show`: filter box on top (`changed()` → `FilterChanged`), rows in
  `egui::ScrollArea::vertical().auto_shrink([false, false])`; empty list draws
  `No queries yet on this database`. Row: `★`/`☆` button → `SetFavorite { id, favorite: !current }`;
  label with `Sense::click()` and `on_hover_text(sql)` → `double_clicked` first (`Run`), else `clicked`
  (`Load`); `context_menu` `Delete` → `Delete(id)`; right-aligned `N×` run count and relative time.
  At most one action per frame: filter change wins over a row action, first row wins otherwise.
- Tests (4, in `#[cfg(test)] mod tests`): whitespace collapse/trim; cut at characters not bytes
  (incl. `é`, `€`, CJK, and the exact-`max_chars` boundary); the whole ladder on both sides of every
  boundary plus a future timestamp; the > 7 d date taken from the entry in UTC (23:30Z, so a local
  date would land on the next day).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings, `197 passed; 0 failed; 3 ignored` (the 3 ignored are the
pre-existing live-target tests), plus the integration/example runs. `cargo test -q --lib ui::history`
runs the 4 new tests. No `#[allow(..)]`, no `unwrap()`/`expect()` outside tests, `Cargo.toml` untouched.

## Also checked, not committed

`show` is drawing code and has no test in the file. To make sure it does not panic, I ran throwaway
headless probes (`egui::Context::run_ui` + `CentralPanel`, synthetic pointer events, no new
dependency) and then removed them: click on the label → `Load(sql)`, second click → `Run(sql)`, click
on the star → `SetFavorite { id: 7, favorite: true }`, right-click → menu with `Delete` →
`Delete(7)`, typed `sel` in the box → `FilterChanged` with `filter() == "sel"`, empty panel → drawn
text `filter queries` + `No queries yet on this database`.

## Open

- The click that starts a double click still emits `Load` one frame before the `Run`; egui gives no
  click delay, documented on `show_row`. If the app should not load on a double click, that is an
  app-side (N-20) decision.
- Wiring is N-20: the app must call `set_entries(store.history(key, panel.filter(), LIMIT)?)` on
  context change and on `FilterChanged`, and pass a wall-clock `now_ms` to `show` (the relative times
  only move if the panel repaints).
- `PREVIEW_CHARS = 60` is a guess for the right-hand panel width; egui truncates the label itself when
  the panel is narrower.

KANBAN-DONE N-18
