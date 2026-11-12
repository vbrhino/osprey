# Review brief A-08 — facet: architecture

You review ONE facet of card A-08. You do not fix anything; you do not commit.

## The card
## Story

As a user with dev and prod containers that share a server name, I want confirm-before-write per profile, so that switching it off on dev never switches it off on prod.

## Scope

- `db_settings` keyed by (profile_id, database) with migration; for Acceptance/Production the effective value is stored OR the environment default
- confirm is judged on the database each statement runs in (after `USE`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: two profiles with the same ServerName do not share the setting
- [ ] test: `USE other; DELETE …` uses `other`'s setting
- [ ] history and favourites may stay server-keyed (note it in the report)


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

# A-08 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (1306 passed).

Findings
- src/ui/app/run.rs:344-349 — confirm dialog names `context.database` (the database the run started in), but the gate may have fired on a `USE other` piece judged by `other`'s setting — the dialog says "master" while `other`'s setting asked; the user confirms against the wrong database name. Gate::Confirm carries no database; return/derive the judged database for the dialog.
- src/ui/app/run.rs:553-561 vs :88-95 — `confirm_writes_on` (bar/state) looks up the `link.confirm_writes` map case-sensitively, `confirm_writes_of` uses ignore-ascii-case, store lookup is NOCASE. Three case rules for one setting; `USE PROD` after a tree toggle on `prod` is judged correctly, but the bar can disagree. Make `confirm_writes_on` delegate to `confirm_writes_of(profile_id, context.database)`.
- src/ui/app/script_pieces.rs (new file, `mod` line in src/ui/app.rs:1281) — architecture.md assigns `ui/app/*.rs` to P-35/Q-xx cards and names no `script_pieces`; a new module + a second T-SQL token walker beside the classifier. Needed for the card's `USE` criterion, but note it as outside the assigned file list (architecture.md also still documents `confirm_writes(&DbKey)` / `db_settings(server_name, database)`; update at merge).
- src/ui/app/run.rs:195-224 — `gate_for` falls back to `decide(.., current)` when the script has no pieces and for non-Mssql kinds: fine. `confirm_writes_of` on a store error silently uses the env default (`Err(_)` swallowed) while `load_confirm_writes` reports `settings_error`; minor inconsistency, acceptable.
- Schema: migration 5 drops all server-keyed settings (only panel rows kept). Acceptable per test; env default re-applies on next `ContextChanged`. Dev/prod settings of existing users are reset — worth a line in the card notes.

Notes (criteria)
- Two profiles, same ServerName: covered (store test + gate tests). `USE other; DELETE` uses `other`: covered (gate.rs:654-674).
- History and favourites stay keyed by `DbKey { server_name, database }` (unchanged, per card).
- Threading: no change; all work on the UI thread, store calls are sync as before.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
