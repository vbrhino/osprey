# R-13 implement r1
- Files: `src/es/mod.rs` (`pub mod console;`), `src/es/console.rs` (Method, EsRequest, parse_console + 9 tests), `src/lib.rs` (`pub mod es;`).
- Verify: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green.
- Open: `#`/`//` lines are skipped also inside a body (Dev Tools behaviour); none otherwise.

KANBAN-DONE R-13
