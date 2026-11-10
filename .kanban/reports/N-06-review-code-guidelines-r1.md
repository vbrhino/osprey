# N-06 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green. No `#[allow]`, no `unwrap`/`expect` outside tests, the public signatures match `.kanban/architecture.md`, and every public item has a `///` doc.

Findings (none block the card):

- src/db/catalog.rs:172: `quote_ident(database)` runs a second time even though `db` (line 161) already holds the same value. Use `format!("{db}.{}.{}", quote_ident(schema), quote_ident(object))`. This removes a duplicate allocation and a second place to keep in sync.
- src/db/catalog.rs:201-202: tiberius `Row::get` panics when a type conversion fails, so it hides a panic in non-test code, and the brief says "an error becomes its message". It is safe today because every query casts both columns to nvarchar (`state_desc` is nvarchar). Prefer `row.try_get::<&str, _>(i).map_err(|e| e.to_string())?.unwrap_or_default()` so a future query change cannot crash the worker.
- src/db/catalog.rs:97-100: `type_codes_in` builds a `Vec<String>` of formatted pieces and then joins them. It is cold code, so this is minor. Folding the pieces into one `String` (`fold` + `write!`) or using `.collect::<Vec<_>>()` would read leaner. This is taste, not a defect.

VERDICT: accept

KANBAN-DONE N-06
