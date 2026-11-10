# P-11 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/model/export.rs` (the file `architecture.md` assigns to P-11). No `Cargo.toml`, `lib.rs`/`mod.rs` or other module change (`pub mod export` was already in `model/mod.rs`).

- Signatures match `architecture.md` exactly: `Format { Csv, Tsv, Json, Markdown, Insert }` with `Clone, Copy, Debug, PartialEq, Eq`; `ALL: [Format; 5]`, `extension`, `label`; `export(rs, rows: Option<Range<usize>>, format, table, out: &mut dyn Write) -> io::Result<()>`.
- Streaming holds: every writer goes row by row into `out`; no whole-output `String` (only per-export `Vec<String>` of column keys/idents, O(columns)).
- Dependencies: `serde_json` (listed in the stack for JSON export) and `db::catalog::quote_ident` (mandated by the card). No new crates, traits or generics; private helpers only.
- Threading: pure function, no channels, no UI or DB coupling; fits "exports run on a short-lived thread with a clone of the result set".
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: clean, 281 passed.

No actionable findings.

VERDICT: accept

KANBAN-DONE P-11
