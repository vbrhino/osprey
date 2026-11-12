# T-10 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all pass.

Findings:
- `src/ui/app/**/*.rs-E` (42 files, ~18k added lines) — `sed -i ''` backup files committed in 755f0e5 (`git ls-files | grep -- '-E$'`) — pure repo pollution: duplicate pre-change sources, diff unreviewable. Remove with `git rm` (and consider ignoring `*-E`).
- `src/ui/app/run.rs:438-441` — `sort_table_tab` clones the whole `TableQuery`, mutates it, then rebuilds `TabSource::Table(table)` — the new `table_mut()` makes this a borrow: `let Some(table) = self.tabs.active().table_mut() else { return }; table.cycle_order(column);`. Needless allocation + the only new direct `TabSource` construction outside tabs.rs/tests, so it also drops the new `use crate::ui::tabs::TabSource` import in run.rs.
- `src/ui/app/view.rs:611-620` — `Clear` arm uses two `if let` (`table_mut`, `index_mut`) on a now-exclusive enum; a `match &mut tab.source` (as done in the `Remove` arm just above) is the idiomatic, consistent form. Taste-level.

VERDICT: rework
KANBAN-DONE T-10
