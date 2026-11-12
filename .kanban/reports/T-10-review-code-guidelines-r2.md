# T-10 review — code-guidelines (r2)

Fixed in 70e0bca; fmt, clippy `-D warnings`, tests pass.

- `*.rs-E` backup files: gone (`git ls-files | grep -c -- '-E$'` = 0).
- `run.rs` `sort_table_tab`: borrows via `table_mut()`; `TabSource` import removed.
- `view.rs` `Clear` arm: `match &mut tab.source`, all variants covered.

No new defects.

VERDICT: accept
KANBAN-DONE T-10
