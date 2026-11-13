# Y-11 review — architecture

Scope: 7 files, all in src/ui (app.rs, app/connection.rs, app/events.rs, app/passwords.rs, password_prompt.rs, tests). No Cargo.toml/lib.rs/mod.rs change. fmt, clippy -D warnings, tests: pass.
Threading: no new thread, channel or blocking call; the write happens on the UI thread at Event::Connected (keychain/vault write, same as the existing edit-profile path).

Findings:
- src/ui/app/connection.rs:239 `save_typed_password` — `save_when_open` is only cleared on connect failure or Connected. If the connect never reaches Connected (user closes the link or the tab before open, or `open_connection` returns early on an already-open link), the flag stays; a later Connected with a stale session password would write it unasked. Low risk (flag is set only with a typed password, same profile), not blocking.
- src/ui/password_prompt.rs:73 — checkbox is also shown when the note is NO_KEYCHAIN (chosen store Os but keychain unusable); the save then fails with PASSWORD_NOT_STORED after connect. Cosmetic, error is surfaced.
- src/ui/app/passwords.rs:186 `save_offer` — store names are string literals here; check they match any existing store-name labels (welcome dialog) to avoid two sources of truth. Taste only.

No over-engineering: one HashSet, one bool in PromptAction, one Option<&str> in the prompt. Vault-locked path reuses AfterUnlock::Save, so unlock stays once per session.

VERDICT: accept
KANBAN-DONE Y-11
