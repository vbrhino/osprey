# R-11 implement r3

## Changed
- No new changes; work from r1 (commit fc32bc3) re-verified, tree clean.
- Files in r1: `src/ui/link.rs`, `src/ui/app/connection.rs`, `src/ui/app/panels.rs`, `src/ui/app/run.rs`, `src/ui/conn_tree.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green, 902 passed, 0 failed. `grep -rn is_kv src`: empty.

## Open
- Caps `ai`, `palette`, `table_tabs` had no `is_kv` branch, so none asked.
- `src/ui/conn_tree.rs` edited outside listed boundaries (last `is_kv` use).

KANBAN-DONE R-11
