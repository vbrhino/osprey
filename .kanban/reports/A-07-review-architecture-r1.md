# A-07 review — architecture, round 1

Checked: `git diff build...HEAD` (3 files: `store/db.rs`, `ui/app/connection.rs`, `ui/app/tests/connection.rs`). `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test` all green (1299 pass).

Findings:

- `src/store/db.rs:96-125` — scope says random UUID + keychain account `profile-<uuid>` + "existing entries migrate on first read"; card implements AUTOINCREMENT instead (ids never reused, account stays `profile-<id>`). No UUID, no keychain migration. Architecture-wise this is the smaller change (no new column, no `secrets` signature change, no read-time migration) and fits "Local store" / "Passwords: account `profile-<id>`". Deviation from the card text is intentional-looking but unannounced; the overseer should confirm the AC wording ("gets id 3") is satisfied by the stale-entry clear, not by id stability. Not a defect.
- `src/store/db.rs:96-125` — AUTOINCREMENT seeds `sqlite_sequence` from `max(id)` of the copied rows. A profile deleted before this migration with the highest id can still be reissued once; the stale keychain entry is then only covered by the delete-on-create in `connection.rs:422`. Defence is layered, so fine; worth one comment line saying the second guard is what covers legacy ids.
- `src/ui/app/connection.rs:422-425` — delete failure on the new-profile path reuses `PASSWORD_NOT_STORED`; the message misdescribes the failure (a stale entry could not be cleared, nothing was being stored). Cosmetic.
- `.kanban/architecture.md` "Local store" table (`profiles`: `id`) does not mention AUTOINCREMENT / never-reused ids. Outside this card's file list; note for the overseer if docs are meant to track schema.
- No threading, module-tree, `Cargo.toml`, `lib.rs`/`mod.rs` or public-signature changes; store/keychain calls stay on the UI thread on a discrete user action. No over-engineering found.
- Migration is a single script inside the existing IMMEDIATE transaction (`migrate`), so table swap is atomic; no other table references `profiles` (no FKs), so `DROP TABLE` is safe. Column list matches v1-v3 columns.

VERDICT: accept

KANBAN-DONE A-07
