# R-03 implement r2
## Changed
- `src/ui/app/tests/env.rs`: test rewritten for the test-coverage finding. Store seeded with a profile, asserted listed; keychain fns count calls: startup reads none, `save` reaches `set_password`, `delete` reaches `delete_password`. Fails if `with_env` ignores `store` or `keychain`.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (889 lib tests).
## Open
- Not covered (optional/minor in review): theme install, repaint wiring, `App::new` failed-store path through `start`.
KANBAN-DONE R-03
