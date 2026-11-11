# A-10 implement r2 (rework after test-coverage review)
## Changed
- `src/ui/profiles.rs`: `split_userinfo` returns `None` for an empty hostname (`http://u:p@`) and treats an empty userinfo password as none, so it no longer wipes a typed password or writes an empty keychain entry. New table test through the form: `user@` keeps the typed password, `@` in the password, path kept, uppercase scheme, whitespace, `@` in the path untouched, non-Elastic kind untouched.
- `src/es/protocol.rs`: the base-url test also asserts `@` in the password is stripped and `@` in the path is kept.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1054 passed).
## Open
- Profiles stored earlier with userinfo in host keep it until re-saved.
- `without_userinfo` (protocol.rs) and `split_userinfo` (profiles.rs) parse the same shape twice; kept deliberately (worker-side defence).
- No test builds the `DbKey` itself; `worker.rs:144` takes it from `base_url`.
KANBAN-DONE A-10
