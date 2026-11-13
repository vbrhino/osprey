# Y-17 implement r2
Addresses review r1 (architecture, test-coverage, code-guidelines).
## Changed
- `src/ui/profiles.rs`: new-profile default no longer applied in `ProfileForm::new` (it rewrote the TLS of a Duplicate, id=None); New already starts SQL/on, and the default follows kind/host changes until the box is touched. `trust_cert` cleared while TLS is off (no stale/insecure trust). `default_encrypt` no longer allocates; `new` takes `profile` directly. Removed the old shape-based tests.
- `src/ui/app/tests/profile_tls.rs` (new, registered in `tests/mod.rs`): kittest per AC (new Redis TLS off, no trust box; new ES https on / http off, typed host; new SQL `Encrypt connection (TLS)` on; saved Redis encrypt=true stays on) plus duplicate keeps TLS and trust box follows TLS.
- `src/ui/app/tests/test_connection.rs`: clicks `TLS`.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1592 passed).
## Open
- Host field located by index (`nth(4)`) in the kittest window; fragile if fields are added.
KANBAN-DONE Y-17
