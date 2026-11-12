# Review brief A-09 — facet: architecture

You review ONE facet of card A-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want secrets masked and my history bounded, so that the tool never shows or keeps more than it must.

## Scope

- Redis `CONFIG GET` masks values of `requirepass`, `masterauth`, `*password*` as `***`
- per AI provider: include server name and last error text yes/no (default no for non-local)
- history retention setting (days, default 90) pruning on start

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [ ] test: a non-local provider prompt carries no server name or error text by default
- [ ] test: entries older than the retention are pruned


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
