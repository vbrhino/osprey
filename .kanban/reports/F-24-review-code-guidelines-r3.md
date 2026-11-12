# F-24 review — code-guidelines (r3)

fmt, clippy -D warnings, cargo test: clean (1420 passed).

Delta since r2 (5263c6f): `GridLink.skip: Vec<usize>` hides the Kill entry on the app's own row.
- No `#[allow]`, no dead code; `skip` is set by `kill_link`, empty in `follow.rs` and grid tests.
- `skip.contains(&source)` is linear but runs only while a menu is open, over at most the own-session rows. Not a defect.
- `kill_link` builds the list with an iterator chain over `row_count()`, borrowing cells (`trim() == "1"`), no allocation per cell.
- New test covers the own-session menu (menu open, no Kill entry).

No findings. r2 items remain fixed.

VERDICT: accept

KANBAN-DONE F-24
