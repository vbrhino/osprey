# Review brief Y-02 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
