# N-19 review — code-guidelines (r2)

Re-review of `27c61eb` against the r1 findings.
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (222 passed, 3 ignored).

## r1 findings

- `src/ui/app.rs` `show_connection`: fixed. The bar now uses `self.session.server.as_deref()` and `self.connected.as_ref()`, so it no longer copies the server line or the profile on every frame.
- `src/ui/app.rs` `record`: fixed. It uses `self.session.context.as_ref()` and passes the key to `record_query` as `&DbKey`.
- `src/ui/app.rs` `connect`: fixed. The profile is moved into `connected`, and only `cfg` is cloned to carry the password.

## New defects from the fix

None found in this facet:

- `Keychain` holds plain `fn` pointers, so it adds no allocation and no `#[allow]`.
- `save` uses a `match` on `(password, store_error.is_none())`, not a chain of `if let`.
- The `show_status` loop borrows both errors.
- The fake-keychain tests use separate ids (701, 721, 722, 731, 741), apart from the single seed for id 1. No other test sends a keychain write for id 1, so the tests running in parallel do not share an entry.

VERDICT: accept
KANBAN-DONE N-19
