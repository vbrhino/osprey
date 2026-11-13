# Review brief Y-02 — facet: architecture

You review ONE facet of card Y-02. You do not fix anything; you do not commit.

## The card
## Story

As a user on WSL or another system without a usable OS keychain, I want Osprey to store my passwords in an encrypted vault I unlock once per session, chosen in a welcome dialog, so that my passwords are kept safely without a keychain.

## Scope

- `secret_store` setting: os / vault / session
- encrypted vault file (Argon2id + XChaCha20-Poly1305)
- welcome dialog on first start and in Settings
- unlock modal, reset, change master password
- moving passwords when switching store

## Out of scope

- profile and connection behaviour beyond asking the chosen store
- syncing the vault between machines

## Acceptance criteria

- [ ] test: a vault written with master password A opens with A and returns every password; with B it fails with 'wrong master password' and leaves the file unchanged
- [ ] test: two writes of the same map produce different ciphertexts (fresh nonce) and the file never holds a password in plain text (grep the bytes)
- [ ] test: a write that fails halfway (temp dir made read-only before rename) leaves the previous vault readable
- [ ] test: switching os -> vault moves every profile password and deletes them from the old store only after all writes succeed; a failing write leaves the old store complete
- [ ] kittest: first start without `secret_store` shows the welcome dialog; with the OS probe failing, `vault` is preselected
- [ ] kittest: connecting a password profile with `vault` and a locked vault shows the unlock modal; Cancel stops the connect
- [ ] no password, master password or key appears in any `Debug` output (test the Debug of the vault and settings types)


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

# Y-02 review — architecture (round 1)

Scope: `git diff build...HEAD` (2c296da, 13f1b81). Verify log green (fmt, clippy, 1494 unit tests).

## Findings

- `src/ui/app/paused.rs:241` — the row-count connection of a paused run still reads `(self.keychain.password)(id)` directly, bypassing `App::read_password`. With `secret_store = vault` the OS keychain holds nothing (moved out on switch), so the count connects with an empty password, or reads a stale keychain password the user no longer uses. The brief requires the app code to be unaware of the store behind the seam; this is the one caller left on the old path. Fix: read via the chosen store (vault unlocked → vault; locked → no count, as an error does today).
- `src/ui/app/passwords.rs:281-286` (`answer_unlock`), `:375-384` (`open_target_vault`, from `switch_store`/`answer_welcome`), `:331-334` (`answer_change_master`) — Argon2id at m=64 MiB, t=3 runs inside `update()` on the UI thread: unlock, create, switch to vault, and change master (two derivations back to back). That freezes the window for roughly 0.3–1 s per derivation, longer on the WSL laptops this card targets. It breaks the rule that the UI never blocks. Fix: derive (and seal/write) on a worker thread and send the `Result<Vault, VaultError>` back over `std::sync::mpsc`. The modal shows "Unlocking…" and polls with `try_recv`, as the count and DB threads already do.
- `.kanban/architecture.md:16,28,1193` (overseer, not the implementer) — the design does not describe Y-02. Line 28 still lists "a master-password vault" as out of scope. No signatures cover the new public items: `pub mod store::vault`, `SecretStore`, `Store::secret_store`/`set_secret_store`, `Settings::secret_store`, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`. The card log says "interface fixed in architecture.md", but no such interface is there. Add the section so later cards build on the real design.
- `src/store/mod.rs:11` — `pub mod vault` exports a module whose items are all `pub(crate)`. Use `pub(crate) mod vault`, as `ui/mod.rs` does for `unlock`/`welcome`.
- `src/ui/app/passwords.rs:57-66, 199-207, 240-245` — the store choice lives in three places: `Secrets::store` (forced to `Os` when unchosen), `Settings::secret_store` (`Option`), and the DB row. Because of that, `welcome_if_unchosen` and `answer_welcome` query the DB again to learn whether a choice was made. Making `Secrets::store` an `Option<SecretStore>` gives one source of truth and drops those re-reads. Not blocking.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
