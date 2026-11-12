# T-09 implement r1

## Changed
- `src/ui/app.rs`: `#[doc(hidden)] pub fn with_spawners` wrapping `with_worker` (no store error, no diagnostics dir, no theme/threads).
- `examples/perf_frames.rs`: scenarios `app_stream_5_links` (5 fake links, 2000 rows x 8 cols per link per frame, 60 frames, whole `App` frame incl. drain_events/add_rows), `app_idle_1m` (1M-row finished set, 60 idle frames), `editor_type_5k` (5000 chars, one keystroke per frame). Fake worker handles, in-memory store, keychain stand-in: no network, no file. Same JSON line format; each scenario validates its content (rows in status line / editor text) or fails. Tests added + table test updated.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1226 lib tests + example tests).

## Baseline (appended to ~/Agent/ce/mssql-ui/perf/baseline-2026-11-11.jsonl)
- app_stream_5_links p95 0.59 ms
- app_idle_1m p95 0.25 ms
- editor_type_5k p95 0.17 ms
None over 16 ms.

## Open
- Stream scenario only draws the active tab's grid; the other 4 links are drained but not rendered (as in the app).
- Links are opened bottom row first so the unfolding tree does not push later rows out of the window.

KANBAN-DONE T-09
