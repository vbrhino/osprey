# Y-17 implement r1
## Changed
- `src/ui/profiles.rs`: TLS label per kind (SQL `Encrypt connection (TLS)`, Redis/ES `TLS`) with hover; trust-cert box only when TLS on (hover added); new-profile default per kind (SQL on, Redis off, ES follows `https://` in host); follows kind and host changes until the box is touched (`encrypt_touched`); saved profiles keep stored value. 4 new tests, 1 test label updated.
- `src/ui/app/tests/test_connection.rs`: field-change test clicks `TLS` (Redis stub has TLS off, so no trust box).
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1590 passed).
## Open
- Tests are in the existing frame/shape harness of profiles.rs, asserting form state plus drawn labels.
KANBAN-DONE Y-17
