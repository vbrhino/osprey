# Q-04 — implement report (r1)

Branch `kanban/Q-04`, commit `87165fe Q-04: store schema v3: profile kind and colour, tab profile`.

## Changed files

Store (the card's three files):

- `src/store/db.rs`
  - migration 3 appended to `MIGRATIONS`: `ALTER TABLE profiles ADD COLUMN kind TEXT NOT NULL DEFAULT 'mssql'`,
    `ALTER TABLE profiles ADD COLUMN color TEXT`, `ALTER TABLE tabs ADD COLUMN profile_id INTEGER`;
    `user_version` is written as `MIGRATIONS.len()` = 3.
  - tests: version expectations 2 → 3 (`the_migrations_create_every_table_and_record_version_three`,
    `a_version_one_file_with_a_profile_migrates_to_three_and_keeps_the_profile`,
    `open_creates_a_missing_parent_directory`, the "newer build" message), plus a new
    `a_version_two_file_with_a_profile_and_a_tab_migrates_to_three_and_keeps_both` (a file left by the
    previous build: migrations 1+2, version 2, one profile and one tab → opens, version 3, profile reads
    back `Kind::Mssql` / `color: None`, tab reads back `profile_id: None`).
- `src/store/profiles.rs`
  - `Kind` (`#[default] Mssql`, `Redis`) with `label()` / `parse()`; `Profile` gains `kind: Kind` and
    `color: Option<[u8; 3]>` at the end.
  - `profiles()` selects `kind, color` (columns 12, 13); `save_profile` writes both, including in the
    `ON CONFLICT … DO UPDATE` set list.
  - `row_to_profile`: an unknown kind text fails the row as
    `rusqlite::Error::FromSqlConversionFailure(..)` → `StoreError::Sql`, mirroring how `environment` is
    read (`get_ref(..).as_str()`); a colour column is read as `Option<String>` and only `#rrggbb`
    (lower-case hex, exactly six digits) becomes `Some([r,g,b])`, anything else `None`.
  - private helpers `color_text` (`Some([r,g,b])` → `#rrggbb` lower-case), `parse_color`, `nibble`,
    `unknown_kind`.
  - tests: `insert_raw` now also writes `kind`; new `an_unknown_profile_kind_fails_to_load_any_profile`,
    `a_colour_is_written_as_lowercase_rrggbb`, `a_colour_the_store_cannot_read_loads_as_no_colour`;
    the existing round-trip and update tests now carry `Kind::Redis` + a colour, so a column dropped from
    the INSERT, the SELECT or the SET list fails them.
- `src/store/tabs.rs`
  - `SavedTab` gains `profile_id: Option<i64>`; `tabs()` selects and `save_tabs` inserts it.
  - new test `save_tabs_keeps_the_profile_of_every_tab` (a bound and an unbound tab round-trip).

Compile fixes forced by the two struct changes (no behaviour change):

- `src/ui/tabs.rs` — `Tabs::saved()` and the test helper build `SavedTab { …, profile_id: None }`.
- `src/ui/profiles.rs` — `new_profile()`, the test `profile()` helper and the expected "New" form profile
  carry `kind: Kind::Mssql, color: None`.
- `src/ui/app/tests/mod.rs` — profile helper gains `kind`/`color` (imports `Kind`).
- `src/ui/app/tests/tabs.rs`, `src/ui/app/tests/catalog.rs` — `SavedTab` literals gain `profile_id: None`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`): clippy finished with no warnings, `cargo test -q` =
616 passed, 0 failed, 4 ignored (lib), plus the integration binaries (43 ignored live-server tests,
2 passed). `cargo fmt --check` clean, no `#[allow(..)]`, no `unwrap()`/`expect()` outside `#[cfg(test)]`,
`Cargo.toml` untouched.

## Acceptance criteria

- migration 3 with the three columns and `user_version = 3` — done.
- version-2 store with a profile and a tab migrates to 3 and keeps both, profile `Kind::Mssql` /
  `color: None`, tab `profile_id: None` — done (new db.rs test).
- `save_profile` / `profiles` round-trip `kind` and `color`, column holds lower-case `#rrggbb`,
  unreadable colour → `None`, unknown kind → `StoreError::Sql(FromSqlConversionFailure)` — done.
- `save_tabs` / `tabs` round-trip `profile_id` — done.

## Left open

- Nothing in the UI writes or reads `kind`, `color` or `profile_id` yet: the profile form still defaults
  to `Kind::Mssql` / `color: None` (Q-05), and `Tabs::saved()` saves `profile_id: None` while
  `Tabs::new` ignores the restored value (Q-14 binds tabs to profiles).
- A colour column holding a non-text value (e.g. an INTEGER) fails `profiles()` instead of reading as
  `None`; only text that is not `#rrggbb` reads as no colour, as the brief specifies.

KANBAN-DONE Q-04
