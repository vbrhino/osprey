# Q-08 — implement report (r1)

Branch `Q-08`, commit `377610c Q-08: Table query: filters and order into a SELECT`.

## Files

- `src/sql/table_query.rs` (new, 453 lines incl. tests) — `FilterOp`, `Filter`
  (`new`, `on_value`, `predicate`), `TableQuery` (`new`, `sql`, `cycle_order`), private
  `quoted` / `is_number` / `eat` / `eat_digits` and `FilterOp::operator`.
- `src/sql/mod.rs` — `pub mod table_query;`, module doc widened to cover query building.

## How it meets the criteria

- `TableQuery::new("shop","sales","orders").sql()` → `SELECT TOP (1000) * FROM [shop].[sales].[orders];`
- predicates joined with ` AND ` after one `WHERE`; ` ORDER BY [c]` / `[c] DESC` last; empty value →
  predicate `Ok(None)` → filter dropped; all empty → no `WHERE`.
- Literals: Text/Other `N'…'`, Date `'…'`, both with `'` doubled; Number bare after a hand-written
  validator (optional `-`, digits, optional `. digits`, optional `e`±digits, nothing trailing);
  Bit only `0`/`1`. A bad Number/Bit value is `Err` naming the column, and `sql()` propagates it.
- `IsNull`/`IsNotNull` ignore the value; `NotEquals` `<>`, `AtMost` `<=`.
- `Filter::new`: Like (Text), Equals (Number/Other), Equals + value `1` (Bit), AtLeast (Date).
  `on_value`: `None,false`→IsNull, `None,true`→IsNotNull, `Some,false`→Equals, `Some,true`→NotEquals.
- All names (db, schema, table, filter column, order column) go through `db::catalog::quote_ident`.
- `cycle_order`: same column asc → desc → `None`; another column starts asc.

13 tests, one per plausible bug (bracket/quote injection, number-validator holes such as `1; DROP`,
`.5`, `1.`, `1e`, `0x10`; empty-value filters; order placement; bit domain; null ops leaking a value;
per-kind defaults; `on_value` mapping; per-column cycle).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished dev profile … no warnings`, `cargo test -q` → `645 passed; 0 failed;
5 ignored` (lib), integration `tests/live.rs` 2 passed, 0 failed. No `unwrap`/`expect` outside
`mod tests`, no `#[allow(..)]`, `Cargo.toml` untouched.

## Left open

- `LIKE` always compares text (`LIKE N'%…%'`), even on a Number/Bit/Date column — SQL Server converts
  the column, which is what a "contains" filter means. `%` and `_` typed by the user stay wildcards
  (not escaped); if the filter bar should treat them literally, that is a Q-11 decision.
- Date values are escaped but not format-checked: a malformed date is refused by the server, so the
  error reaches the user as a query error rather than a filter-bar error.
- `top` is a public field (default 1000) with no upper bound; nothing on this card sets it.
- No UI wiring: the filter bar (Q-11) and the table tab (Q-24) consume this.

KANBAN-DONE Q-08
