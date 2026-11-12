# F-18 implement r1

## Changed
- `src/ui/theme.rs`: `Tone` enum, `tone_color`, `bracket_fill` (all `pub(crate)`).
- `src/ui/editor.rs`: private highlighter (SQL, redis-cli, console + JSON), cached layouter on the `TextEdit`
  (spans and galley kept until text, engine, width or scale change), bracket match wash. 6 tests via `Editor::show`.
- `examples/perf_frames.rs`: scenario `editor_scroll_50k` (50 000 lines, 60 frames, 16 ms) + test.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
`PERF_ONLY=editor_scroll_50k cargo run --release --example perf_frames`: median 0.2 ms, p95 0.2 ms (budget 16).

## Open
- Whole buffer is coloured once per text change and the galley cached, not literally "visible lines only":
  a TextEdit needs the full galley. Off-screen comment starts are correct for that reason; typing in a
  50k-line buffer relayouts the whole text (as plain egui does).
- The scenario drives a bare `egui::Context` (accessibility off). Under the kittest harness (accesskit always on)
  even a plain `TextEdit` of 50k lines costs ~69 ms/frame in egui's accesskit tree update; not fixable in the editor.
- No new public items; `Cargo.toml` untouched.

KANBAN-DONE F-18
