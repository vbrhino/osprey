# M-13 — implement report (r1)

Branch `kanban/M-13`, commit `850d221 M-13: App: wire worker, form, editor, session and grid into the window`.

## Files changed

| File | What |
|---|---|
| `src/ui/app.rs` | `App` (fields exactly `worker, session, form, editor, selected_set, widths`), `App::new`, `impl eframe::App`, `on_exit`, 2 tests |
| `src/main.rs` | `NativeOptions { viewport: ViewportBuilder::default().with_inner_size([1200.0, 800.0]), .. }` → `eframe::run_native("mssql-ui", …, App::new(cc))`; placeholder `Blank` app removed |

## How the criteria are met

- **not connected** — `egui::Window::new("Connect").collapsible(false).resizable(false)` shown every frame while `session.server` is `None`; `form.show(ui)` returning `Some(cfg)` sends `Command::Connect`. The window has no close button (egui only adds one via `.open(&mut bool)`), so it cannot be dismissed into a dead end.
- **connect error in the form** — `drain_events` copies the message of an incoming `Event::ConnectFailed` into `form.error` (rendered red by `connect.rs`). Mirrored on the event, not read from `session.connect_error`, so a stale error does not reappear while a new attempt is in flight.
- **connected** — top bar shows `session.server` and a `Disconnect` button → `Command::Disconnect`.
- **Cmd/Ctrl+Enter** — `Editor::show` returns the SQL; `App::run` ignores it when `session.server` is `None` or `session.is_running()`, else `session.start_query()` → `Command::Execute { query_id, sql }` and `selected_set = 0`.
- **events** — `drain_events` at the top of every frame: `while let Ok(ev) = events.try_recv() { session.apply(ev) }`. Nothing ever blocks on the worker.
- **tabs + grid** — `CentralPanel`: `Result {n} ({rows} rows)` as `selectable_label`s in a wrapped row, then `show_grid` for `sets[selected_set]`.
- **widths** — `widths.len()` kept equal to `sets.len()` by `resize`; a set's widths are computed on the first frame it has rows (`column_widths(rs, 200, char_width, 40.0, 400.0)`) and cached until the query is replaced.
- **status bar** — `Running {rows}` → `"{rows} rows…"`, `Done` → `"{rows} rows in {secs:.2} s"`, `Failed(msg)` → `colored_label(error_fg_color, msg)`, `Idle` → nothing.
- **exit** — `on_exit` sends `Command::Shutdown`.
- A closed command channel (DB thread gone) is surfaced as `Status::Failed("the database thread stopped")` instead of being dropped.

## 0.37 API notes (differ from the brief's pointers)

- `App::ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)` — not `update`; panels take `&mut Ui`, so `Panel::top(…).show(ui, …)`.
- `TopBottomPanel`/`SidePanel` are merged into **`egui::Panel`** in 0.37 (`Panel::top("editor").resizable(true)`); `CentralPanel::default().show(ui, …)`.
- `on_exit(&mut self, Option<&eframe::glow::Context>)` — `glow` is re-exported by `eframe`, so no new dependency.
- `Ui::fonts(…)` no longer exists; `glyph_width` needs `&mut`, so `ui.fonts_mut(|f| f.glyph_width(&font_id, '0'))` with `font_id = TextStyle::Body.resolve(ui.style())`.

## Tests

Two, both through the private seams because `eframe::Frame` cannot be built in a test (no drawing tests, per the brief):

- `a_query_starts_only_when_connected_and_idle` — the app is built on test channels; asserts no `Execute` when not connected, `Execute{query_id:1,…}` when connected+idle, and none while running.
- `on_exit_ends_the_db_thread` — real `App::new` on `CreationContext::_new_kittest(egui::Context::default())`; after `on_exit`, `commands.send` must start failing within 5 s (the worker ends its loop on `Shutdown`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy `Finished dev profile` with no warnings; `cargo test -q` → 82 passed / 0 failed / 2 ignored (lib), 6 ignored (`tests/live.rs`, needs a server), 2 passed (example). Both new tests pass. `cargo build --release` also compiles; a 5 s smoke run of `target/release/mssql-ui` produced no output and no panic.

## Left open

- Last acceptance criterion — `cargo run --release` against a live server streaming 1 M rows with a responsive window — is the overseer's check; no server was reachable from this worktree (`tests/live.rs` stayed ignored).
- No query cancel/timeout, per deferred scope in `architecture.md`.

KANBAN-DONE M-13
