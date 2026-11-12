# F-21 review — code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]` added.

Findings (none a defect):

- src/sql/script_as.rs:100 — doc says "a view when `primary_key` and `foreign_keys` are empty"; the discriminator is `is_table` (line 107) — doc contradicts the code.
- src/sql/script_as.rs:179 — doc "`[a], [b]` for the columns that are written" on `writable`, which returns `Vec<&ScriptColumn>`, not text — stale/wrong doc.
- src/sql/script_as.rs:275 — `primary_key: &Option<ScriptKey>`; idiomatic is `Option<&ScriptKey>` (call with `primary_key.as_ref()`).
- src/sql/script_as.rs:165 — `ScriptAs::Exec` arm in the Table match is unreachable (handled at line 138); dead arm, only there for exhaustiveness. Restructure so `Exec` is not matched twice.
- src/sql/script_as.rs:259, 290, 313, 321 — `push_str(&format!(..))` allocates a temporary; use `write!`/`writeln!` into the `String`. Not hot, taste.
- src/sql/script_as.rs:4 / src/db/catalog.rs:4 — module cycle: `sql::script_as` imports `db::catalog::quote_ident`, `db::catalog` imports `sql::script_as` types. Compiles, but the pure generator depends on the DB layer for a string helper.

VERDICT: accept

KANBAN-DONE F-21
