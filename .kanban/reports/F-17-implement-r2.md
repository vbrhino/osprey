# F-17 implement r2 (rework after reviews)

## Changed
- `src/sql/params.rs`: `paste_binds` no longer panics when bind positions have gaps (error `no bind for parameter N`); removed dead `DECLARE` branch; `is_statement_word` helper; `is_date` checks days per month/leap year.
- `src/sql/lex.rs`: `Token::start_in(source)` replaces the pointer arithmetic in params.
- `src/ui/app/params.rs`: one label constant (`PASTE_WITH_BINDS`), memory doc matches behaviour.
- Tests added: impossible dates/clock/`T` separator, bind gaps, bind order/brackets/false/NVARCHAR/DATE/non-numeric (`sql/params.rs`); Cancel, editor Run + Paste-with-binds button wiring (`tests/params.rs`); Redis `?` runs without prompt (`tests/redis.rs`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1401 lib tests pass).

## Open
- Explain does not prompt for parameters (not in AC).
- Remembered values are session-only.
- `start_in` still uses pointer offset, now in one place in lex.rs.

KANBAN-DONE F-17
