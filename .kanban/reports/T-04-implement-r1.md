# T-04 implement r1

## Changed
- `src/engine/mod.rs`: `TreeKind {Objects, Keys, Indices}` + exhaustive `Kind::tree()`.
- `src/ui/tree.rs` (new): `enum Tree` with `new(kind)`, `reset`, `apply`, `explorer_mut`/`keys_mut`/`indices_mut`; one test.
- `src/ui/link.rs`: `Link.tree` replaces `explorer`, `keys`, `indices`.
- `src/ui/conn_tree.rs`: `match tree`; no `Kind::`, no `caps()` outside test constructors.
- `src/ui/app.rs`, `app/connection.rs`, `app/everywhere.rs`, `app/search.rs`: use `link.tree`.
- Test constructors and accessors: `app/tests/{mod,catalog,es}.rs`, `conn_tree.rs` tests.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1227 passed).

## Open
- `TreeKind` is an added public item (needed as `Kind::tree()`'s return type; the architecture does not name it).
- Live/UAT suites not run.

KANBAN-DONE T-04
