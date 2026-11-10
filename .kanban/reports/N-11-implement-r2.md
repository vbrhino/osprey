# N-11 — implement r2

Round 1 verdicts: architecture accept, code-guidelines accept (3 minor), test-coverage **rework** (3 findings).
All six findings applied; only `src/store/profiles.rs` touched.

## Changed

`src/store/profiles.rs` (+50 / −27):

Test-coverage (rework):

- `save_profile_inserts_a_new_row_and_updates_the_row_of_its_id` →
  `save_profile_inserts_a_new_row_and_updates_every_field_of_its_id`: the update now changes **every**
  field (folder, name, environment prod→dev, host, port, database `Some`→`None`, user, trust_cert,
  encrypt, read_only) and compares the whole `Vec<Profile>` instead of `(id, name, host)`.
- `profiles_are_ordered_by_folder_then_environment_then_name`: added a second `Dev` profile in folder
  `a`, inserted as `5 dev` **before** `4 dev`, so the name tie-break is exercised.
- `delete_profile_removes_its_row_and_a_missing_id_is_ok`: two profiles saved, one deleted, the other
  asserted to remain (still checks a missing id is Ok).

Code-guidelines:

- Port test comment no longer claims `as u16` panics on −1; it names the real bugs: a wrapped port, and
  one bad row failing the whole `profiles()` call when the column is read as `u16`.
- Sort comment now gives the real reason for sorting in Rust: an environment this build does not know
  sorts with the `Production` it loads as, where `ORDER BY` on the label would sort it by spelling.
- `row_to_profile` borrows the label: `row.get_ref(3)?.as_str()?` instead of `row.get::<_, String>(3)?`.

Architecture: no action; its two notes are non-blocking and unchanged (upsert on `Some(id)`, port 0).

## Mutation check — the strengthened tests bite

| Mutation | Result |
|---|---|
| drop `read_only = excluded.read_only` from the SET list | update test FAILED |
| drop `environment = excluded.environment` from the SET list | update test FAILED |
| sort by `(folder, environment)` only (no name) | ordering test FAILED |
| `DELETE FROM profiles` without `WHERE` | delete test FAILED |

File restored from `/tmp/N11-profiles.rs` after each mutation; final file verified below.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean; clippy `Finished dev profile …`, no warnings; `cargo test -q` →
163 passed / 0 failed / 2 ignored (lib), 2 passed (bench_ingest), 6 ignored (`tests/live.rs`, never run —
no server touched). `cargo test -q store::profiles` → 8 passed.

## Commit

`48e0031 N-11: review round 1: update test covers every column, name tie-break and one-row delete,
borrowed environment label` on `kanban/N-11` (not pushed; r1 was `339d48a`).

## Open

- Nothing outside `src/store/profiles.rs`; no dependency added, no `#[allow]`, no `unwrap`/`expect`
  outside tests.
- `save_profile(Some(id))` is an upsert: a `Some(id)` whose row is gone re-inserts that id (architecture
  r1 accepted this; N-17/N-19 must not use it to detect a vanished row).
- Deleting a profile does not remove its keychain entry — N-12 (`delete_password`), wired by N-19.

KANBAN-DONE N-11
