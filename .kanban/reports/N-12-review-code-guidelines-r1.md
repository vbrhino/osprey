# N-12 review — code-guidelines, round 1

Scope: `git diff build...HEAD` — `src/store/secrets.rs` (+68). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow(..)]` in `src/`.

Findings:
- `src/store/secrets.rs:44-45` — (nit, non-blocking) `Ok(()) => Ok(())` and `Err(keyring::Error::NoEntry) => Ok(())` are two arms with one body; `Ok(()) | Err(keyring::Error::NoEntry) => Ok(())` says "gone either way" in one arm.

Nothing else: borrows `&str`, the one `format!` is needed for `Entry::new`, `match` used for the error split, single `keychain_error` mapper, no dead code (all items `pub` and re-exported via `store::secrets`).

VERDICT: accept

KANBAN-DONE N-12
