# N-11 — implement r1

## Changed

- `src/store/profiles.rs` (only file, 389 lines): `Environment` (+ `ALL`, `label`, `parse`),
  `Profile`, `impl Store { profiles, save_profile, delete_profile }`, private `row_to_profile`,
  `#[cfg(test)] mod tests` with 8 tests.

## How the constraints were met

- Environment stored as its label; `parse` looks the label up in `ALL`, so label and parse cannot drift.
  An unknown label loads as `Environment::parse(..).unwrap_or(Environment::Production)` — deliberately
  not `unwrap_or_default()` (that would be `Local`, the careless colour).
- Order: SQL has no `ORDER BY`; `profiles()` sorts in Rust with
  `(&a.folder, a.environment, &a.name).cmp(&(&b.folder, b.environment, &b.name))`.
- `port` is read as `i64` and mapped with `u16::try_from(port).unwrap_or(0)`: 70000 and -1 both load as 0,
  no wrap, no panic.
- Password: not among the columns written, and `row_to_profile` sets `password: String::new()`.
- `save_profile` is one statement: `INSERT … ON CONFLICT (id) DO UPDATE SET …`, with `id` passed as a
  parameter (`NULL` when `id` is `None`, so SQLite assigns the rowid). Returns
  `profile.id.unwrap_or_else(|| last_insert_rowid())`. Consequence worth a reviewer's eye: a `Some(id)`
  whose row is already gone re-inserts that id instead of failing — which keeps the profile's keychain
  account (`profile-<id>`, N-12) pointing at the same profile.

## Tests (each catches one bug, named above the test)

1. `save_profile_inserts_a_new_row_and_updates_the_row_of_its_id` — update inserting a second row / fresh id
2. `saving_a_profile_never_keeps_its_password` — password reaching the file, or being read back
   (asserts over *every* column of the row via `SELECT *`, so a newly added column is covered too)
3. `profiles_round_trips_every_field_of_a_profile` — a column dropped or swapped (database `None`/`Some`,
   the three booleans set differently between the two profiles)
4. `profiles_are_ordered_by_folder_then_environment_then_name` — ordering by label/name only
5. `environment_labels_round_trip` — a label changing, or parse not undoing label
6. `an_unknown_environment_label_loads_as_production` — `unwrap_or_default()` painting prod as Local
7. `a_port_outside_the_u16_range_loads_as_zero` — `as u16` wrapping 70000 / panicking on -1
8. `delete_profile_removes_its_row_and_a_missing_id_is_ok` — delete failing on a missing id

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile …` with no warnings; `cargo test -q` → 163 passed, 0 failed,
2 ignored (lib) + 2 passed (bench_ingest example) + 6 ignored (tests/live.rs, never run — no server
touched). `cargo test -q store::profiles` → 8 passed.

## Commit

`339d48a N-11: store profiles by folder and environment, never with their password` on
`kanban/N-11` (not pushed).

## Open

- Nothing outside `src/store/profiles.rs` was touched; no dependency added.
- Deleting a profile does not remove its keychain entry — that is N-12 (`delete_password`), to be wired
  by N-19 where `ProfileAction::Delete` is handled.
- `save_profile` with a `Some(id)` that is not in the store re-inserts that id (upsert); if the board
  wants that to be an error instead, say so and it becomes an `execute` + `changes()` check.

KANBAN-DONE N-11
