# P-02 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/store/db.rs` and `src/store/settings.rs`, as `architecture.md` assigns (store/settings.rs P-02; migration 2 in store/db.rs). No `Cargo.toml`, `lib.rs` or `mod.rs` change. Schema v2 matches the Local store table (`db_settings` keyed `(server_name, database)`, `ai_providers` id/name/program/args/local/is_default, `tabs` keyed `position`, `profiles.ai_local_only INTEGER NOT NULL DEFAULT 0`); migration 2 runs inside the existing IMMEDIATE migration transaction, `user_version` = `MIGRATIONS.len()` = 2. Public signatures `confirm_writes(&self, &DbKey) -> Result<Option<bool>, StoreError>` and `set_confirm_writes(&self, &DbKey, bool) -> Result<(), StoreError>` match exactly. No new traits, generics or abstractions; no threading surface touched. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, store tests: green.

Findings:

- src/store/db.rs:94 — `Store` doc still reads "holding profiles, query history and favorite tables"; after v2 it also holds database settings, AI providers and tabs — doc is current truth; P-22/P-28 readers get a wrong picture of what the file holds. Non-blocking.

VERDICT: accept
KANBAN-DONE P-02
