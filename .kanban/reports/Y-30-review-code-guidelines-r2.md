# Y-30 review — code-guidelines, round 2

`cargo fmt --check`, clippy `-D warnings` clean; `cargo test -q` all green (1711 passed).

## Round-1 findings

- `day` byte-index panic — fixed: ten bytes checked as ASCII `-`/digits via `all_digits(&bytes[..])` before any `&text[..]` slice, so every slice boundary is ASCII; test `a_date_column_holding_anything_else_is_drawn_as_it_came` covers `2026-11-1é`.
- NULL `text()` twice per cell — fixed: hoisted to `null_text` (grid.rs:265).
- `NullDisplay::entry` duplication — fixed: `_ => self.text()`.
- Grid submenu copy-paste — fixed: shared `choices` helper, one small fn per submenu.
- `ColumnType::parse` lowercase `String` per column — fixed: `named` uses `eq_ignore_ascii_case` against const tables, no allocation.
- `write_tsv` / single-cell double allocation — minor, not defects; left as is, acceptable.

No new defect from the fixes.

VERDICT: accept

KANBAN-DONE Y-30
