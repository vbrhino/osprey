# Review brief N-17 — facet: architecture

You review ONE facet of card N-17. You do not fix anything; you do not commit.

## The card
## Story

As a user with credentials for several clients and environments, I want a connection manager that groups my profiles by folder (e.g. `Acerta/DICCO`) and environment, colours each environment, and edits a profile with a password field and a read-only switch, so that I connect with one click and see at once how careful I must be.

## Scope

- `src/ui/profiles.rs`: `ProfileAction`, `ProfileManager`, `grouped`, `environment_color`, tests

## Out of scope

- storing (the app calls the store and the keychain)
- import/export
- test connection button (later)

## Acceptance criteria

- [ ] `grouped` returns folders sorted, each with its profiles by environment then name; an empty folder name sorts first as `(no folder)`
- [ ] list: per folder a collapsing header; per profile a row `name · env label` with a coloured env chip and a `RO` mark when read-only; double-click or `Connect` → `Connect(profile)`
- [ ] `New` opens an empty form with `read_only` **on**, environment `Local`, port 1433, host empty, `trust_cert` and `encrypt` on
- [ ] `Edit` opens the selected profile; the password field is empty and means `keep the stored password`; typing one → `Save { password: Some(..) }`, else `password: None`
- [ ] `Save` validates with `crate::ui::connect::validate` plus a non-empty name; a failure shows in red and returns nothing
- [ ] `Delete` asks a confirmation in the form (`Delete <name>?` Yes/No) before returning `Delete(id)`
- [ ] `environment_color`: Production red, Acceptance orange, Test yellow, Dev green, Local grey; distinct from each other
- [ ] `set_error` shows a message (e.g. a keychain or connect failure) under the list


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

# N-17 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/profiles.rs` (+490). `ui/mod.rs` already had `pub mod profiles;`. No `Cargo.toml`, no other module. Public signatures (`ProfileAction`, `ProfileManager::{new,set_profiles,set_error,show}`, `grouped`, `environment_color`) match `architecture.md` exactly. No threads, no blocking, no store/keychain calls: pure UI state, as specified. `cargo fmt --check && cargo clippy --all-targets -D warnings && cargo test -q`: green.

## Findings

- `src/ui/profiles.rs:17` — `#[derive(Clone, Debug, PartialEq)]` on `ProfileAction` derives a `Debug` that prints `Save { password: Some("…") }` in clear text. — `architecture.md` (Local store) requires that no panic, log or `{:?}` leaks a password; `ConnConfig` hand-writes its `Debug` for exactly this reason (`conn/config.rs:6`). The spec declares `ProfileAction` with no derives, and nothing in this card (tests included) uses `Debug`/`Clone`/`PartialEq` on it, so the derive adds a leak path for N-19 (`app.rs`) to step into with a `{:?}` or an `assert_eq!` failure message. Fix: drop the derives, or hand-write `Debug` redacting `password` as `ConnConfig` does.
- `src/ui/profiles.rs:146-151` (minor, non-blocking) — `Delete` stays enabled while a form is open and `open_form(true)` replaces it, silently discarding an unsaved `New`/`Edit`. `Edit`/`New` are disabled while a form is open; `Delete` is not, which is inconsistent. Disable it on `form_open` too, or keep the form and only set `confirm_delete` when it edits the selected profile.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
