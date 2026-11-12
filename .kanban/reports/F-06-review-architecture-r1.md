# F-06 review — architecture (round 1)

Scope: `git diff build...HEAD` (8 files). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Layering, threading and files touched are fine: pure `model/delta.rs`, UI state in `ui/app/refresh.rs`, run goes through the existing DB-thread channel, no new traits or generics.

## Findings

1. `src/ui/app/refresh.rs:73-78, 253` — changed cells are computed (`Refresh::changed`) but never drawn. The only reader is the `"{n} changed"` label in `show_refresh_menu`. No grid or `view.rs` code reads it. Scope and architecture.md:1255 both say changed cells are highlighted for one cycle. This is a missing feature, not taste. Fix: pass `changed` for the active tab to the grid renderer and tint those cells. Clear it on the next run (`send_refresh` already does).
2. `src/ui/app/refresh.rs:107-121` — architecture.md:1254 says a hidden tab stops the refresh. Here a hidden tab keeps its `Refresh` and resumes when shown again, with a stale `next_at`, so it fires at once with no stop. Nothing is sent while hidden, which meets the acceptance criterion. If "stops" is the contract, drop the refresh when the tab is not active. Otherwise document the pause semantics. Low severity.
3. `src/ui/app/refresh.rs:178-185` — `start_refresh` reads `self.query_sql` for the script, a field global to the app and not per tab. With several tabs, `query_sql` can belong to another tab's last run, so the refresh may run the wrong script. The tab's own sql should be the source (as `tab.editor.text` or a per-tab record). Medium.

## Not findings
- Minimum 10 s is enforced in `Refresh::new` (`MIN_EVERY`).
- The gate check requires `check_read_only` and `Gate::Run { allow_write: false }`, so a read-only profile refreshes only approved scripts.
- A failed run removes the refresh and the tab's status shows the error.
- Compare clamps negative deltas to zero.

VERDICT: rework

KANBAN-DONE F-06
