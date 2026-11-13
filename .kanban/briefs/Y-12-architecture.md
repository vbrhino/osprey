# Review brief Y-12 — facet: architecture

You review ONE facet of card Y-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with several PCs, I want to export my connection profiles and import them elsewhere, so that I set them up once.

## Scope

- export selected profiles to a file
- optional passwords sealed with an export password
- import with preview and per-profile skip/replace/keep both
- passwords into this PC's chosen store

## Out of scope

- sync or cloud
- settings, history, favorites, AI keys

## Acceptance criteria

- [ ] test: export then import into an empty store yields equal profiles (all fields but id)
- [ ] test: the file without passwords contains no password; with passwords no password appears in plain text and a wrong export password opens nothing
- [ ] test: a tampered sealed block is rejected and changes nothing
- [ ] test: import with 'skip' leaves an existing profile untouched, 'replace' overwrites it, 'keep both' adds '<name> (2)'
- [ ] test: a read-only profile imports read-only
- [ ] kittest: export dialog with Include passwords asks the export password twice and refuses a mismatch
- [ ] kittest: importing a file with passwords into a vault store writes them to the vault; connecting needs no prompt (live SQL)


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

# Y-12 review — architecture (r1)

Scope: `git diff build...HEAD` (4 commits, 14 files). `cargo fmt --check` clean; no change to `Cargo.toml`, `Cargo.lock`, `lib.rs`.

## Findings

- `src/ui/app/transfer.rs:363-399` (`store_imported_passwords`) — import writes passwords on a second path beside the profile-save flow (`src/ui/app/connection.rs:446-470`) and drops that flow's invariant: on `PasswordChange::Write` it never clears `session_passwords[id]`. `open_connection` (`connection.rs:178-180`) prefers the session password, so a *Replace* of a profile the user typed a password for this session connects with the **old** password, also when the file points the profile at another host — the old server's password goes to the new one. Why: credential sent to the wrong server; state owned by the save flow is bypassed. Fix: `self.session_passwords.remove(&id)` for every applied profile before writing (or route through one shared "profile saved, password changed" helper used by both paths).
- `src/ui/app/transfer.rs:366-370` — same bypass, second invariant: the save flow erases any entry under a **new** profile's account (`connection.rs:463-466`, "whatever sits under its account is a stranger's"); import of a new profile / *keep both* without password yields `PasswordChange::Keep` and erases nothing. Why: diverging rules for the same event (new profile saved). Fix: new ids get `Erase` when the file has no password.
- `src/store/transfer.rs:76-84, 334-336` — raw SQL on `db_settings` (`SELECT … WHERE profile_id = ?`, `DELETE … WHERE profile_id = ?`) outside `store/settings.rs`, which owns that table (P-02) and already has `confirm_writes`/`set_confirm_writes`. Why: table schema knowledge now in two modules; a migration of `db_settings` must find both. Fix: add the two queries as `Store` methods in `settings.rs` (e.g. `confirm_writes_of(profile_id)` / `clear_confirm_writes(profile_id)`); this is the card's own surface, no new public API beyond the store's.
- `.kanban/architecture.md` (module tree, public interfaces) — has no entry for Y-12: neither `store/transfer.rs` nor `ui/transfer.rs` is listed, no signatures, although the card log says "interface fixed in architecture.md". Not an implementer defect; overseer should add both files (and `store/vault.rs` `seal`/`unseal`, `TreeAction::Export`) to the tree so later cards see them.
- `src/ui/conn_tree.rs:115` — `ids: Vec<i64>` is built for every folder on every frame, used only when `Export…` is clicked. Why: per-frame allocation in the tree's draw path. Fix: collect inside the `clicked()` branch.

## Holds

- Threads: Argon2 seal/unseal runs on short-lived threads, results via `std::sync::mpsc`, `try_recv` per frame, repaint from the thread; store/keychain/unlocked-vault writes on the UI thread only on user actions — matches architecture.md "Threads and data flow".
- Crypto: one implementation; `vault.rs` refactor (`seal_with`/`open_with`, empty context = old layout) keeps existing vaults readable. No second cipher, no new crate.
- Visibility: new items are `pub(crate)`; only new `pub` item is the `TreeAction::Export` variant, needed for the menu entries in scope.
- No superfluous traits/generics; fn-pointer seam for `rfd` follows the existing `Keychain` pattern.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
