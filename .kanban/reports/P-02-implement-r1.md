# P-02 — implement r1

Commit `ec9b88b` — "P-02: Store schema v2 and confirm-before-write settings" (branch-local, not pushed).

## Changed files

| File | Change |
| --- | --- |
| `src/store/db.rs` | `MIGRATIONS` gains script 2: `db_settings (server_name, "database", confirm_writes, PRIMARY KEY (server_name, "database"))`, `ai_providers (id INTEGER PRIMARY KEY, name, program, args TEXT NOT NULL, local, is_default)`, `tabs (position INTEGER PRIMARY KEY, title, sql)`, `ALTER TABLE profiles ADD COLUMN ai_local_only INTEGER NOT NULL DEFAULT 0`. `user_version` now lands on 2 through the existing loop. Tests: schema-shape test renamed/extended to the six tables + version 2; new test for a v1 file; the three tests that pinned version 1 (newer-build message, missing-parent-dir, cross-process race) now pin the current version. |
| `src/store/settings.rs` | `impl Store { confirm_writes(&DbKey) -> Result<Option<bool>, StoreError>; set_confirm_writes(&DbKey, bool) -> Result<(), StoreError> }` — `query_row(...).optional()` and `INSERT … ON CONFLICT (server_name, "database") DO UPDATE SET confirm_writes = excluded.confirm_writes`. Four tests. |

No other file touched; `Cargo.toml` unchanged. Public items are exactly the two signatures of `architecture.md`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`):

- `cargo fmt` — no residual changes.
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings, no `#[allow(..)]`.
- `cargo test -q` — unit: 252 passed, 0 failed, 3 ignored (was 247 passed); `tests/live.rs`: 22 ignored; examples: 2 passed. Exit 0.

Tests were mutation-checked (each mutation reverted afterwards):

- upsert → plain `INSERT`: 2 settings tests fail (UNIQUE violation).
- `WHERE server_name = ?` (drop the database): all 4 settings tests fail.
- drop the `ALTER TABLE … ai_local_only` line: `a_version_one_file_with_a_profile_migrates_to_two_and_keeps_the_profile` fails.

No connection to port 1433 was made.

## Acceptance criteria

- [x] migration 2 adds `db_settings`, `ai_providers`, `tabs`, `profiles.ai_local_only INTEGER NOT NULL DEFAULT 0`; `user_version = 2`
- [x] a version-1 file with a profile opens, migrates to 2, keeps the profile (`ai_local_only` reads 0)
- [x] never set → `None`; after `true` → `Some(true)`; after `false` → `Some(false)`
- [x] two databases on one server, and one database name on two servers, are independent

## Open / notes for review

- Nothing left open. `tabs`, `ai_providers` and `ai_local_only` are schema-only here; their queries are P-22, P-28 and P-03.
- `ai_providers.name` has no UNIQUE constraint and `is_default` no partial unique index — `architecture.md` keys that table on `id` only, so P-28 owns any uniqueness rule for names/defaults.
- `profiles.rs` still lists its columns explicitly, so the new column does not disturb it until P-03 reads and writes it.

KANBAN-DONE P-02
