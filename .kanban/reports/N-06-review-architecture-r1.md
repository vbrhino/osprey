# N-06 review — architecture, round 1

Scope check: `git diff build...HEAD` touches only `src/db/catalog.rs` (the file `architecture.md` assigns to N-06). No `Cargo.toml`, `lib.rs` or `mod.rs` changes. Public items match the fixed signatures exactly: `ObjectKind`, `Node`, `Item` (same derives), `quote_ident`, `children_query`, `children(&mut Client<Compat<TcpStream>>, &Node) -> Result<Vec<Item>, String>`. No threads, channels or shared state introduced; `children` is a plain async fn for the DB thread to call. `cargo fmt --check`, `clippy -D warnings`, `cargo test` all green.

Findings (minor, non-blocking):

- `src/db/catalog.rs:60` — `KINDS` repeats the `ObjectKind` variant list by hand. A fifth kind gets an exhaustive-match error in `type_codes` but is silently left out of the Schemas filter. Small cost; optional: build the Schemas code list from one source, or note the coupling in the doc comment.
- `src/db/catalog.rs:96` — `type_codes_in(impl Iterator<Item = &'static str>)` is generic only because of the Schemas `flat_map`. Taking `&[&str]` and flattening at the call site would be simpler. Taste, not a defect.
- `src/db/catalog.rs:201-202` — `Row::get` panics on a type mismatch, and a panic kills the DB thread that owns the client. It cannot happen today because every query casts both columns to nvarchar. Optional: `try_get(..).ok().flatten()` would make that guarantee local to this function.

VERDICT: accept
KANBAN-DONE N-06
