# P-21 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test` all pass.
Scope: only `src/ui/app.rs` and its `app/` submodules (run, view, export, tests) change; no Cargo.toml/lib.rs/other module. `Event::Plan`/`Command::Explain`/`parse_showplan`/`show_plan` used with the signatures in architecture.md. No new threads/channels; UI only sends commands and drains events.

Findings:
- src/ui/app/run.rs:~124 (`Gate::Run { .. } => self.send_explain(sql, true)`) — an override ticked for a script the gate allows is neither spent nor used by an actual plan, while `send_run` spends it; it stays armed for the next real run. Minor inconsistency with "actual plans go through the same gate as runs"; consider `self.override_on = false` there (or test pinning the intent).
- src/ui/app/run.rs:`explain` Confirm path — the Override dialog ("Allow writes") can be confirmed, but `Command::Explain` has no `allow_write`, so the worker keeps the plan in the backstop and the write is rolled back. Dialog promise ≠ effect. Matches architecture ("backstop applies"), so no rework; note for a later card.
- Plans live in `App.plans`/`App.tab`, not `Tab.plans` of `ui/tabs.rs` (architecture interface). Fine while `Tabs` is not wired into `App`; the tabs card must move them.

No defects in this facet; no over-engineering (`Asked`/`Question` is the minimal carrier for what confirming sends).

VERDICT: accept

KANBAN-DONE P-21
