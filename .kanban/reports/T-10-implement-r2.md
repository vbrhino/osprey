# T-10 implement r2

## Changed
- Removed the 43 committed `src/**/*.rs-E` sed backup files (`git rm`).
- `src/ui/app/run.rs`: `sort_table_tab` borrows via `table_mut()` (no clone, no `TabSource` import).
- `src/ui/app/view.rs`: `Clear` arm is a `match &mut tab.source`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1265 passed). `git ls-files | grep -- '-E$'` is empty.

## Open
- Optional accessor-returns-None test (test-coverage, minor) not added.

KANBAN-DONE T-10
