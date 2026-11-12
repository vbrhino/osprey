# A-19 implement r1

## Changed
- `src/model/export.rs`: `ExportOptions { null_token, bom, formula_guard, typed }` (Default = old behaviour) and `export_with(.., options, out)`; `export` delegates with defaults.
  - CSV/TSV: NULL token (quoted like any field), UTF-8 BOM, `'` prefix for `= + - @` cells (numbers in numeric columns exempt; prefix goes inside CSV quotes).
  - JSON typed: numbers bare (valid JSON numbers only), bit as true/false. INSERT typed: numbers/bit/`0x…` binary bare. Binary in JSON stays `"0x…"` text.
  - 5 new model tests (one per option).
- `src/ui/app.rs`, `src/ui/app/export.rs`: `export_options` field on `App`; Export menu gets checkboxes (BOM, Guard formulas, Typed JSON/INSERT) and a "NULL as" box; options reach the export thread. Copy keeps defaults.
- `src/ui/app/tests/export.rs`: 1 test that options reach the written file.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1244 lib tests pass, existing export tests unchanged).

## Open
- Architecture lists no options API; `ExportOptions` and `export_with` are the two public additions the card needs.
- Options are not persisted across restarts.

KANBAN-DONE A-19
