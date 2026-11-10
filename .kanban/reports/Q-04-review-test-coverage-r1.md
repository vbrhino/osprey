# Q-04 review — test-coverage (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green (616 passed).

## Criteria vs tests
- Migration 3 columns + `user_version = 3`: `the_migrations_create_every_table_and_record_version_three`, `..._opens_a_fresh_file...` (version 3), v2 migration test — covered.
- v2 store with profile + tab opens, migrates, keeps both, `Kind::Mssql` / `None` / `profile_id: None`: `a_version_two_file_with_a_profile_and_a_tab_migrates_to_three_and_keeps_both` — covered; fails if the `DEFAULT 'mssql'` is dropped or a column is missing.
- `kind`/`color` round trip: `profiles_round_trips_every_field_of_a_profile` and `save_profile_inserts_a_new_row_and_updates_every_field_of_its_id` (both kinds, Some/None colour, update path) — covered. Lower-case `#rrggbb` in the column: `a_colour_is_written_as_lowercase_rrggbb` reads the raw column — covered.
- Unreadable colour → `None`: `a_colour_the_store_cannot_read_loads_as_no_colour` (7 shapes: word, no `#`, short, long, upper case, non-hex, empty) — covered.
- Unknown kind → `StoreError`: `an_unknown_profile_kind_fails_to_load_any_profile` — covered.
- `profile_id` round trip: `save_tabs_keeps_the_profile_of_every_tab` (Some + None, order kept) — covered.

## Findings (minor, none blocking)
- src/store/profiles.rs `an_unknown_profile_kind_fails_to_load_any_profile` — stores one bad row only, so "fails to load *any* profile" (a valid sibling row must not leak out) is not asserted. A lenient impl that skips bad rows would still fail here only by returning an empty list, not an error, so the core behaviour is caught; adding a valid sibling row would pin the doc claim.
- src/store/profiles.rs update test — only `None → Some` colour on update. `Some → None` (clearing a colour) is untested; a `COALESCE(excluded.color, color)` style bug would pass.
- src/store/profiles.rs `a_colour_the_store_cannot_read...` — no non-ASCII six-byte case (e.g. `#ééé`); `parse_color` works on bytes so it returns `None`, but the case is unpinned.

VERDICT: accept

KANBAN-DONE Q-04
