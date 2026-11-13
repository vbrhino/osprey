# Y-14 implement r1
- `src/ui/app/transfer.rs`: `Dialog.open_file` is `Box<dyn Fn() -> Option<PathBuf>>`, `save_file` is `SaveFile` (private alias of `Box<dyn Fn(&str) -> Option<PathBuf>>`, needed for clippy type_complexity); native defaults unchanged.
- `src/ui/app/tests/transfer.rs`: removed the three path statics, `path_in`, `point` and the fixed-path fns; tests pass closures capturing their own file.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green. `cargo test --lib -- --include-ignored tests::transfer` with live SQL env: 5/5 runs pass in parallel (6 tests each).
- Open: none.

KANBAN-DONE Y-14
