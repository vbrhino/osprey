# A-12 implement r1

## Changed
- `src/model/cell.rs`: varbinary no longer cut (`MAX_BINARY_BYTES` and `…` removed); f32/f64 via `write_float` (Debug form: exponent for extreme values, `.0` stripped); tests: 3 000-byte binary in full, `1e300`/`1e-300`/whole floats, numeric at money max `922337203685477.5807`.
- `src/ui/grid.rs`: untouched; display cut already lives there (`DISPLAY_CHARS`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open: money
- tiberius 0.13.0 decodes `money`/`smallmoney` to `ColumnData::F64` inside the driver (`money.rs` decode: `(high<<32 as f64 + low)/1e4`). The wire integer is gone before `write_cell` sees it, and `F64` from money is indistinguishable from `float`.
- `922337203685477.5807` therefore cannot render exactly from a real money column within cell.rs/grid.rs. Only the `Numeric` path is exact (tested).
- Needs a decision: patch/replace tiberius money decode (Cargo.toml out of bounds), or rewrite money columns to `CAST(... AS decimal(19,4))` in the query layer.

KANBAN-BLOCKED A-12: money acceptance criterion unreachable — tiberius decodes money to f64 before write_cell; needs driver patch or query rewrite outside the card's boundaries.
