# P-02 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/store/db.rs`, `src/store/settings.rs`).
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean (252 passed).

## Findings

- `src/store/db.rs:94` — `Store` doc still says "holding profiles, query history and favorite tables"; migration 2 adds `db_settings`, `ai_providers`, `tabs`. Docs are current truth; the type doc now undersells what the file holds. Same sentence in `src/store/mod.rs:1` (untouched file, same staleness). Minor, fix in passing.
- `src/store/settings.rs:11-20` — `let setting = …optional()?; Ok(setting)` binds a local only to rewrap it; `Ok(self.conn().query_row(…).optional()?)` says the same. Nit, not blocking.
- `src/store/settings.rs:51-53` (test) — the `FROM db_settings ORDER BY 1` continuation line carries extra leading spaces inside the string literal, unlike the other multi-line SQL in the store. Cosmetic.

No clones, no needless allocations, no `#[allow]`, no dead code. `params!` borrows `DbKey` fields; upsert mirrors `history.rs` idiom. Migration 2 matches `architecture.md` schema table.

VERDICT: accept
KANBAN-DONE P-02
