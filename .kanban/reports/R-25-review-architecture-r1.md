# R-25 review — architecture, round 1

Diff: `git diff build...HEAD` (src/db/worker.rs, tests/live.rs only). fmt, clippy -D warnings, `cargo test -q` (904 unit, rest ignored/live) green.

Findings: none.

- Scope held: no other module, Cargo.toml, lib.rs/mod.rs touched; `model/sort.rs` untouched.
- `sql_type_name` is a private pure `fn(ColumnType) -> &'static str`, exhaustive match without wildcard (a new driver variant breaks the build), exactly the card's mapping.
- Table test covers all 35 variants; the non-Other `value_kind` check excludes exactly udt/null/sql_variant/*binary/image/uniqueidentifier.
- `columns_of` uses it; live pin asserts `"int"` with the reason; unused `tiberius::ColumnType` import removed from tests/live.rs.
- Threading/channel rules unaffected. No extra abstractions.

VERDICT: accept

KANBAN-DONE R-25
