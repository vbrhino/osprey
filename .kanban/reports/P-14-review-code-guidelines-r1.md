# P-14 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code found.

Findings (all minor, none a defect):

- src/ui/app.rs `show_results`: `let flat = vec![MIN_SAMPLED_WIDTH; ..]` allocates every frame; before, it was only built when `widths[index]` was empty. Build it only in that branch (e.g. `let flat; let widths = if empty { flat = vec![..]; &flat } else { .. }`) — per-frame hot path.
- src/ui/app.rs `copy_set`: `String::from_utf8_lossy(&out).into_owned()` copies the whole buffer (up to 100 000 rows) even when valid; `String::from_utf8(out)` reuses it (fall back to lossy only on `Err`).
- src/ui/app.rs `show_cell_viewer`: `columns()[cell.col].name.clone()` clones the column name every frame the viewer is open; borrowing needs the `self.cell[index] = None` reset moved after the panel, otherwise acceptable.
- src/ui/app.rs `copy_set`: early `return Err(..)` inside a `.map` closure, then a 3-arm `match` on the `Option<Result>`; a plain `let Some(set) = .. else { return }` + `if rows > MAX { self.copy_error = ..; return }` reads flatter.

VERDICT: accept

KANBAN-DONE P-14
