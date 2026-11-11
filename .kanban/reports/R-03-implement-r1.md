# R-03 implement r1
## Changed
- `src/ui/app.rs`: `Keychain` + fields public with docs; `App::with_env(ctx, store, keychain)`; private `start` (theme, spawners, AI thread) shared by `new` and `with_env`; `with_worker` takes `keychain`.
- `src/ui/app/tests/mod.rs`: two `with_worker` callers pass `fake_keychain()`; `mod env;`.
- `src/ui/app/tests/env.rs`: kittest test, panicking keychain, startup shows `Run`.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
## Open
- Test lives in `tests/env.rs` (brief says tests/* allowed), not at file bottom.
KANBAN-DONE R-03
