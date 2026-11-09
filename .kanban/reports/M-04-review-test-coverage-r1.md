# M-04 review — test-coverage, round 1

Diff judged: `git diff build...HEAD` (src/model/cell.rs only). fmt, clippy, 15 cell tests: green.
Each finding below was confirmed by mutating a scratch copy: the mutant passes all 15 tests.

## Findings

- src/model/cell.rs:136 (`write_fraction`, `{nano:09}`) — no test has a fraction with a leading zero. Mutant `{nano}` (zero padding dropped) passes: `.1234567` → nano 123456700, `.5` → 500000000 are both 9 digits already. In production `13:45:00.05` would show as `13:45:00.5`, and `.0000001` as `.1`, so the AC "fraction digits as stored" breaks silently. Add a time/datetime2 case such as `Time::new(495_000_500_000, 7)` → `13:45:00.05`, plus one at 100 ns → `.0000001`.
- src/model/cell.rs:109 (`bytes.len() > MAX_BINARY_BYTES`) — the boundary is untested. Mutant `>=` passes because the only test uses 1025 bytes. A binary of exactly 1024 bytes would show `…` even though nothing was cut. Add an exactly-1024-byte case that ends in hex with no `…`. Also add a short exact case (e.g. `[0x0A, 0xBC]` → `0x0ABC`) so the nibble order and the full output are pinned, not just a prefix and suffix.
- src/model/cell.rs:103 / test `text_is_appended_to_what_is_already_there` (:347) — the AC "appends to `out` (existing content kept)" is tested only on the `write_displayed` path (I32, and Bit/Numeric in sequence). Mutant `out.clear()` in `write_binary` passes. The binary, guid and chrono paths (`write_chrono` and `write_fraction`, which slices from `mark`) never start from a non-empty `out`. Write Binary, Guid, DateTime2 with a fraction, and DateTimeOffset into a pre-filled `out` and assert the prefix survives (one table-driven test is enough).

VERDICT: rework

KANBAN-DONE M-04
