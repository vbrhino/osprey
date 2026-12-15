# A-14 implement r1
- Changed: replaced profile name `<client>` -> `example` in tests (src/ui/conn_tree.rs, src/ui/profiles.rs, src/ui/app/tests/{connection,es,gate,redis,run}.rs); `Rhino` -> `Alice` in src/model/result.rs test.
- Verified: `git grep -il '<client>\|<system>\|<owner>\|/Users/' -- src tests examples assets Cargo.toml` empty; `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1054 passed).
- Open: nothing.

KANBAN-DONE A-14
