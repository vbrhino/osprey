# Y-40 implement r3 (rework round 4)

## Changed
- `src/ui/grid.rs`: `Forms` cache (per source row/col, keyed on cell address+length, reset on format change); canonical fast path back (`needs_form`: no detection unless formats non-canonical, a 10/13-digit number, or a multi-line `{`/`[` cell); hover text borrows the shown text; stale comment fixed; unit test `a_json_cell_is_detected_once_over_ten_frames` (counter, 100 cells x 10 frames).
- `src/ui/app.rs`, `app/view.rs`, `app/run.rs`: `forms` per slot, cleared with the widths/results; `examples/perf_frames.rs` passes `Forms`.
- `src/ui/value_view.rs`: `Value::of` flattened; `Entry::holds` compares id, length and 64 bytes at both ends (no MiB compare); single entry (evicted on selection change); object fields capped at `MAX_OBJECT_FIELDS`; tests: parse-once on a <1 MiB JSON, same id other bytes, multi-byte cut at the boundary, `document` rejects/accepts, object cap.
- `src/ui/app/tests/value_pane.rs`: real separator drag + store read-back, Copy puts the whole (3 MiB) value, "no cell picked", no pane on a non-key tab.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — all pass (1867 lib tests; the release-only perf test not hit).
Live suites not run (no query touched).

## Open
- Object keys draw sorted (serde_json without `preserve_order`); unchanged.
- Cell viewer and pane both show the Copy button on key tabs (owner decision, as before).

KANBAN-DONE Y-40
