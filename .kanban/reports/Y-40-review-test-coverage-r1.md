# Y-40 review — test-coverage, round 1

fmt, clippy `-D warnings` and `cargo test -q` are green (1857 passed). Findings below are gaps, not failures.

## Findings

1. src/ui/value_view.rs (`a_cell_shown_over_ten_frames_is_read_once`) — the document is built over 1 MiB, so `Value::of` cuts it, the cut is no document, and the kind is `Text`. The perf criterion asks for "a selected 1 MiB JSON value", and the test never exercises the cached `Arc<serde_json::Value>` tree. A regression that re-parses JSON per frame (or caches only text) passes. Use a JSON value just under `MAX_VALUE_BYTES`, assert `Kind::Json`, and add a parse counter or a pointer check on `json`.
2. src/ui/app/tests/value_pane.rs (`the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves`) — vacuous for its second half. The store is seeded with 500, nothing is dragged, and the test reads back 500. A pane that writes the store every frame, or never writes on a drag, passes. Name promises "saves only when it moves" but neither a changed width being persisted nor an unchanged width staying unwritten is tested. Drag the resize handle (or drive `remember_value_width`) and assert the stored width changes once, and not during `primary_down`.
3. src/ui/value_view.rs (`cut`, via `Value::of`) — no test with a multi-byte character straddling byte 1 MiB. If the back-off breaks, a valid UTF-8 text value is classified `Hex` instead of `Text`. Add a value of 3-byte chars whose boundary falls mid-character and assert `Kind::Text` with `bytes().len() <= MAX_VALUE_BYTES`.
4. src/ui/value_view.rs (`cached` / `Entry::holds`) — no test that the same cell id with different bytes yields a new value. A result re-read in place (same row/col, new text) would show a stale pane if `holds` broke. Call `cached` twice with the same id and different sources and assert different values; also assert the same bytes yield `Arc::ptr_eq`.
5. src/ui/app/view.rs (`COPY` button) — the `Copy` button from the scope is untested. Click it in the kittest harness and assert the clipboard output holds `Antwerpen`.
6. src/ui/app/tests/value_pane.rs — no test for the "no cell picked" state, and none that a non-key tab (SQL/table) has no pane. A pane showing on every tab, or a stale value after the pick clears, goes unnoticed.
7. src/ui/value_view.rs (`document`) — no test that a non-document is `Text`: `[oops`, `{` or a bare quoted string (`"x"`), and that leading whitespace before `{` still parses. Also missing: empty `{}` / `[]` leaves and nested groups. These are the plausible classification bugs.
8. src/ui/value_view.rs (`moment_text`) — range edges are untested: `999_999_999`, `1_000_000_000`, `3_999_999_999`, `4_000_000_000`, and the millis equivalents. Negative numbers and numbers with spaces are untested. The 1e9..4e9 / 1e12..4e12 bounds are a requirement; off-by-one goes unnoticed.
9. src/ui/value_view.rs (`hex_line`) — only a single 3-byte line is tested. A second line (offset `00000010`), a printable byte in the ASCII column, and the padding of a short last line are untested; the hex column alignment can break unnoticed.
10. src/ui/grid.rs — `column_widths` is tested for the epoch suffix but not for a compacted JSON cell (width must come from the one-line form). A seconds-epoch cell and a JSON cell with a long second line are also untested in the grid. Low priority.
11. src/store/settings.rs (`the_value_pane_width_is_stored...`) — the zero/negative/NaN fallback (`filter`) and the `set_value_pane_width` clamp to 1.0 are untested. Low priority.

Criteria map: JSON/date (covered), hex `00 ff 10` (covered), 3 MiB cut (covered, also asserts note), kittest `city` → `text · 9 B` (covered), perf (weak, see 1).

VERDICT: rework

KANBAN-DONE Y-40
