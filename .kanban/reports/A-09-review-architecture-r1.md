# A-09 review — architecture facet, round 1

Checked: `git diff build...HEAD` (13 files, no Cargo.toml/lib.rs/mod.rs changes). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: clean.

## Findings

1. src/ui/app.rs:325-327 — a failed `prune_history` is written into `store_error`, which means "the store is not usable". `store_error.is_none()` gates keychain writes and deletes (src/ui/app/connection.rs:417, 453), and `save` returns early on it when `store` is None. A prune failure (locked file, disk full) therefore makes the keychain password step of profile save/delete behave as "no store", although the store opened fine. A housekeeping failure should not change store state. Report it another way (log or a separate status) or ignore it. Real defect.

2. src/ui/settings.rs (draw, `DragValue` retention) — `changed()` fires every frame while dragging, so each step sends `SettingsAction::HistoryRetention` and writes SQLite on the UI thread, then `reload_ai_providers` runs (src/ui/app/ai.rs:226+) and reloads providers needlessly. Low impact; save on `drag_stopped`/`lost_focus`. Taste, not a blocker.

3. src/ui/settings.rs, `Settings.history_retention_days` — the field holds a second copy of a stored setting and the UI never re-reads it after a failed store write, so UI and store can disagree. Minor.

4. src/store/history.rs:`prune_history` — starred entries are exempt; the card says only "older than retention are pruned". Defensible and tested, but an undeclared rule: the retention label ("Keep history for N days") does not say that 0 = all, nor that stars stay. Optional: say so in the UI label/hover.

5. .kanban/architecture.md interfaces — `AiProvider` and `SettingsAction` gain public items (`share_server`, `share_error`, `HistoryRetention`, `Settings.history_retention_days`, `Store::{history_retention_days,set_history_retention_days,prune_history}`, `DEFAULT_RETENTION_DAYS`) beyond the fixed signatures. Required by the card, so acceptable; the architecture doc should be updated by the overseer.

## Checked, no issue
- Masking happens at reply shaping (kv/reply.rs) for array and RESP3 map replies, so export/copy see `***`; matches `requirepass`, `masterauth`, `*password*` case-insensitively; Nil values stay Nil. Live test added (ignored).
- Provider flags default false for new providers; migration 6 keeps old behaviour for existing providers (`= local`). Context builder drops server name and error text when not shared; test covers the default non-local prompt.
- Prune runs once on start; threading rules untouched (no new threads/channels). No extra traits/generics.

VERDICT: rework

KANBAN-DONE A-09
