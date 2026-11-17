# Y-44 review — code-guidelines, round 1

`cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q`: clean. No `#[allow]` added.

Findings (all minor, none blocks):

- src/ui/grid.rs `column_types` — now builds a `Vec<ColumnType>` and parses every column type on every frame, for every grid (SQL, Redis too); before, it returned an empty Vec while formats were canonical. Only `instant_like` needs the type, and only for `date` columns. Hot path: skip it when no column is `date`/formats canonical, or look the type up lazily.
- src/ui/grid.rs `array_summary` — `field.strip_suffix('s')` / `ends_with('s')` pluralisation gives `1 addres`, `1 statu`, `2 address` for fields that end in `s` naturally. Edge case; cheap fix is a documented limitation or leave the name as-is when the field is not a regular plural.
- src/ui/grid.rs `document_summary`/`array_summary` — `serde_json::Value` spelled out 6×; `use serde_json::Value` reads shorter.
- src/ui/grid.rs `column_widths`, `Forms::of`, `build`, `dress` — positional `documents: bool` threaded through 4 layers and 10 call sites (`…, false)`). A bool arg reads badly at call sites; fold into `CellFormat`-like context or a small struct. Taste, not a defect.
- src/ui/app/view.rs `weak_column` — `.then(|| …).flatten()` is a roundabout `Option`; an early `if tab.index().is_none() { return None; }` then `position(..)` is plainer.
- src/es/reply.rs `index_count` — collects all distinct indexes into a Vec only for a `> 1` test; a `spans_indexes` that stops at the first differing `_index` does no allocation and expresses the intent.
- src/es/reply.rs `scores` — matches any object key named like a clause, including a field name (`{"term":{"match":"x"}}`) or a clause inside `filter`/`must_not`; over-reports `_score`. Matches the card's wording ("a `match`"), so acceptable; note only.
- src/ui/grid.rs test `an_array_of_scalars_…` — `format!("\"tag{tag:02}\"",)` has a stray trailing comma.

VERDICT: accept

KANBAN-DONE Y-44
