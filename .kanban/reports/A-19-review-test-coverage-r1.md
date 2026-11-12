# A-19 review — test-coverage, round 1

Ran `cargo test -q`: 1244 passed, 0 failed (existing export tests included).

## Findings

1. src/ui/app/tests/export.rs:329 — the wiring test sets `typed: false` and writes CSV only. If `export_outcome` or `write_export` dropped `typed`, or the typed flag never reached JSON/INSERT, no test fails. Why it matters: "tests per option" — `typed` is the one option with no wiring test. Fix: also run a JSON or INSERT export with `typed: true` through `write_export`.
2. src/model/export.rs (typed_json test, ~line 850) — typed JSON never covers a `bit` cell that is not `0`/`1` (for example a NULL bit, or a "True" text), and no Number column holds a non-numeric string. A regression to `Some(flag)` without the `"0"|"1"` guard would emit invalid JSON for those values and pass. Low severity; one extra cell would close it.
3. src/model/export.rs (formula_guard test) — the `1` (bit) and `0x` (binary) cells are not guarded either way, so they assert nothing. The cases that matter are missing: a numeric column holding a non-number starting with `-` or `+` (e.g. `-Infinity`, `+abc`) must be guarded, and the header row must stay unguarded. A `needs_guard` that skipped any numeric-kind column would pass today. Low-medium.
4. src/model/export.rs — `null_token` containing a tab or newline in TSV (sanitised by `tsv_field`) is untested; only a comma in CSV is. A NULL token that breaks the TSV row structure would pass. Low.
5. src/model/export.rs (typed_insert test) — `0x` (empty binary) and numeric forms like `1e5` or `-0.5` are not covered for INSERT; empty `0x` is exercised only in CSV, where it asserts nothing about hex handling. Low.

No test restates the implementation or duplicates another. `null_token` and `bom` are fully covered; each of the four options has a test, and the existing default-path tests are unchanged.

VERDICT: accept

KANBAN-DONE A-19
