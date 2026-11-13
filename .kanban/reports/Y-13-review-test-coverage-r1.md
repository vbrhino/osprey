# Y-13 review r1 — test-coverage

cargo test -q: green. Live ES tests are `#[ignore]`, not run here.

## Findings
1. src/es/reply.rs:22-26 (`asks_marks`) — only the uppercase escape `` is tested (reply.rs ~567). The raw-char branch and the lowercase `` branch have no test. The `to_ascii_lowercase` handling is the new logic of this card; dropping it, or breaking the raw-char check, leaves every test green. Add two `shape` tests: body with raw U+E000 and body with `` each give a `match` column.
2. src/es/reply.rs:430-441 (`write_value`) — stripping is tested for a top-level string `_source` value only. Strings inside arrays/objects take the `other` branch (`{other}`), which keeps U+E000/U+E001; this is neither covered nor stripped. AC "a cell value containing U+E000 outside the match column shows without it" is only half proven for nested values. Either add a test (`_source: {"tags": ["a\u{E000}"]}`) and strip, or document scalar-only scope.
3. src/es/reply.rs:539-547 (`data_cells_drop_the_match_markers`) — asserts only `_source` col 3. Does not show the stripping is not applied to the `match` column itself in the same set (a hit with both marked highlight and marker-bearing data). A stripping regression that also hits the match cell would be caught only by other tests; low risk, optional.

VERDICT: rework
KANBAN-DONE Y-13
