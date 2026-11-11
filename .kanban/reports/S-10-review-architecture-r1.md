# S-10 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope: card names connection.rs + password_prompt.rs; extra touches are app.rs (2 fields + 1 call) and ui/mod.rs (`pub mod`). Both unavoidable wiring, not a finding. No Cargo.toml/lib.rs change. No new traits/generics.

Findings:
- src/ui/password_prompt.rs:46 — `egui::Id::unique(MODAL)` mints a new id every frame; the const doc says "so its state survives across frames", which it cannot. Modal/area state resets each frame and a fresh entry piles up in egui memory per frame while the prompt is open. Use `egui::Id::new(MODAL)`.
- src/ui/app/connection.rs:167-176 — a typed password is cached in `session_passwords` and wins over the keychain with no way out. A wrong password is reused on every reconnect, never re-prompted (the keychain is never consulted, so no failure triggers the prompt). Editing the profile and saving a new password does not update/clear the entry (`set_password` fails → "not stored", map untouched). The user is stuck until restart. Clear the entry on connect failure of a typed password and/or on profile save/edit (same place as the removal at connection.rs:414).
- src/ui/app/connection.rs:172 — `profile_error` is still set when the prompt opens, and is not cleared on Esc/Connect; a stale keychain error stays in the status line after cancel. Clear it in `answer_password`, or drop it if the prompt replaces it (test still asserts it at tests/connection.rs ~219).
- src/ui/app/connection.rs:511 — prompt stays open if its profile is deleted meanwhile; `answer_password` then reinserts a password for a gone id (leak of the secret in memory until exit). Close the prompt in the delete path when `prompt.profile.id == Some(id)`.
- src/ui/password_prompt.rs:11 — `PartialEq` on `PromptAction` unused; drop it.

VERDICT: rework
KANBAN-DONE S-10
