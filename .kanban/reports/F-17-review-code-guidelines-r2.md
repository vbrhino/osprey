# F-17 review — code-guidelines (round 2)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean (1401 passed). No `#[allow]`.

## Round-1 findings

- params.rs:91-98 index panic — fixed: `binds.get(..).ok_or_else(..)?`, covered by `binds_that_do_not_cover_the_positions_are_refused_not_panicked`.
- params.rs:222-224 dead `DECLARE` block — fixed: removed.
- params.rs:108 pointer arithmetic — fixed enough: moved into `Token::start_in` (lex.rs), documented, single place; no new defect.
- keyword scan duplication — fixed: `is_statement_word` used in both places.
- if-let chain at :59-74 and `key.clone()` at :28 — unchanged; taste/minor, not defects. No action required.

## New defects from the fixes

None. The leap-year/month-length date check and the `PASTE_WITH_BINDS` title reuse are correct and tested.

VERDICT: accept

KANBAN-DONE F-17
