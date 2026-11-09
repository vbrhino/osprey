# M-04 review — test-coverage, round 2

Diff judged: `be948de..437ebde` (src/model/cell.rs). fmt, clippy, 15 cell tests: green.

## Round-1 findings (re-checked by mutating a scratch copy)

| r1 finding | Status | Mutant now killed |
|---|---|---|
| fraction leading zero (`{nano:09}`) | fixed (`time` covers `.05` and `.0000001`) | `{nano}` |
| 1024-byte boundary + exact short binary | fixed (exactly 1024 has no `…`; `0x0ABC`) | `>` → `>=` |
| append only tested on the `write_displayed` path | fixed (`every_value_is_appended_to_the_text_already_there`) | `out.clear()` in `write_binary`, `write_offset`, `write_fraction` |

## New defect introduced by the fix

- src/model/cell.rs:375 (`datetime2_prints_the_stored_fraction_digits`, case `(1_234_500) → "13:45:00.12345"`) — the new case asserts the opposite of the current AC. The AC reads: datetime2(7) `2026-11-09 13:45:00.1234500`, exactly scale fraction digits, no dot at scale 0. The test pins trailing-zero trimming, so it would FAIL on the correct behaviour, and no test covers the AC's form. The `time` cases at :411-414 (`.5`, `.05`, `.0000001` at scale 7) and `datetimeoffset` (`.5` at scale 7) pin the same trimming. The AC revision (brief 21:24:34) came after commit 437ebde (21:24:16), so the implementer could not have known. Still, the suite now guards the wrong rule, which matters because a correct implementation would fail these tests.
  - Fix: make datetime2/time/datetimeoffset print exactly `scale` digits. Then assert `.1234500` at scale 7, a scale-3 value (e.g. `.120`), and a scale-0 value with no dot. Make the `time` example `13:45:00.5` a scale-1 value, and update the `.05`/`.0000001` and append-test expectations to 7 digits.
  - If the overseer meant trimming after all, the AC must change instead of the tests.

VERDICT: rework

KANBAN-DONE M-04
