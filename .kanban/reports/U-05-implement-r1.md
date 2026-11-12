# U-05 implement r1

## Changed
- `src/ui/editor.rs`
  - `lay_out`: layout per line, kept in `LaidOut.paragraphs`; lines before and after the edit reuse their galley, the whole is joined with `Galley::concat` (same split rule as egui's own paragraph cache).
  - `sql_respan` / `sql_spans_from`: T-SQL re-lex from the start of the first touched line (or the run reaching into it) until a line start no old run straddles; later runs are the old ones shifted. Other engines still lex in full.
  - `colored_job` takes a line slice plus its base offset.
  - test `typing_a_block_comment_open_or_closed_recolours_the_lines_below`; test helper `color_of` now reads glyph mesh colours (the joined galley's job carries one plain section).
- `examples/perf_frames.rs`: doc comment of `editor_type_script` only.

## Measurement (`PERF_ONLY=editor_type_50k cargo run --release --example perf_frames`)
- before: median 76.9 ms, p95 88.6 ms
- after: median 2.9 ms, p95 3.0 ms (budget 16)
- `editor_type_5k` p95 0.2 ms, `editor_scroll_50k` p95 0.2 ms: ok

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1435 lib tests pass).

## Open
- An edit that opens a block comment re-lexes and re-lays out to the end of the buffer (one-off cost, like before).
- Redis/console engines re-lex in full per keystroke (line layout is reused).

KANBAN-DONE U-05
