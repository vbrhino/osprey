# F-24 review — code-guidelines (r2)

fmt, clippy -D warnings, cargo test: clean.

r1 findings:
- Unreachable Kill entry — fixed. Dispatch moved to view.rs before `follow_link`; `is_kill_entry` resolves the entry by label from the same `grid_links` the grid draws. New test clicks the menu in a free-query tab and checks the question names session, login, host, open tx, statement.
- Index arithmetic in follow.rs — fixed (removed; follow.rs back to original).
- String allocations in `target_of` — fixed (borrows `&str`; only `format!`/statement collect allocate).
- Double clone in `send_kill` — minor, unchanged, not a defect.

No new defects in the fix.

VERDICT: accept
KANBAN-DONE F-24
