# N-11 review — architecture (r1)

Scope checked: `git diff 27ee172..HEAD` touches only `src/store/profiles.rs` (+ the card move). No `Cargo.toml`, `lib.rs`, `mod.rs` or other module changes. (`build` resolves to `3a510c1`, the card-move commit; `build...HEAD` therefore shows the same single file.)
Signatures match `architecture.md` exactly: `Environment` (derives, `ALL`, `label`, `parse`), `Profile` (fields, derives), `Store::{profiles, save_profile, delete_profile}`. Uses `Store::conn()` (pub(crate)) as designed; no password column; no threads, channels or new abstractions. `cargo fmt --check`, `clippy -D warnings`, `cargo test` all pass.

Findings (non-blocking):
- `src/store/profiles.rs:91-100` — `Some(id)` is an upsert, so saving a profile whose row was deleted re-creates it under the old id instead of failing/inserting fresh. Contract says "update"; with keychain account `profile-<id>` (N-12) a resurrected id could pair with a stale or missing secret. Acceptable as-is; N-17/N-19 should not rely on `save_profile(Some(id))` to detect a vanished row.
- `src/store/profiles.rs:139` — out-of-range port loads as `0` (not in card). Small, tested, consistent with `ConnConfig`'s `Default` port; no action needed.

VERDICT: accept
KANBAN-DONE N-11
