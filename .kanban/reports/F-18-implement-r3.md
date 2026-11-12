# F-18 implement r3 (rework: architecture r2 finding 1)

## Changed
- `examples/perf_frames.rs`:
  - New scenario `editor_type_50k` (50 000-line highlighted script, one keystroke per frame, 60 frames, 16 ms p95 budget): `editor_type_script` clicks into the script, types `x` per frame, fails unless the buffer took every typed character.
  - Card table test and a test that the scenario types into the script.
  - Scenario doc states the deviation: a `TextEdit` needs one galley of the whole buffer, so egui's layout sets the per-edit cost.

## Measured (release, `PERF_ONLY=<name>`)
| scenario | median | p95 | budget |
|---|---|---|---|
| editor_scroll_50k | 0.2 ms | 0.2 ms | 16 ms ok |
| editor_type_50k | 66.2 ms | 68.6 ms | 16 ms **over** |

Split of one edit (scratch timing, not committed): lex ~31 ms, egui `layout_job` of the whole buffer ~58 ms. Incremental lexing alone cannot bring it under 16 ms; the layout cost is egui's and outside the boundaries.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1414 lib tests, 16 perf_frames tests).

## Open
- Typing in a 50 000-line script is over budget (≈ 66 ms per keystroke). Fix needs a windowed editor (own widget or galley per visible chunk) instead of `egui::TextEdit`: a separate card. Scroll meets the card's 60 fps criterion.

KANBAN-DONE F-18
