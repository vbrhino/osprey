# U-01 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test` all pass.

Scope: diff touches only `src/db/health.rs`, `src/ui/filter_bar.rs`, `src/ui/health_widget.rs` (the three named files). No public signature changed; `show_filter_bar` keeps its existing 4-arg form. No new thread/channel use; no new abstractions or traits.

Findings:
- src/ui/health_widget.rs:43-51 — pill size fixed by overriding `TextStyle::Small` with the Body font inside a scope, because `theme::pill` hard-codes `TextStyle::Small` and theme.rs is out of scope. Works and is local, but couples to pill's internal style choice; if `pill` changes style, the test (galley size) catches it. Minor, taste only — no action required.
- .kanban/architecture.md:888 — documents `show_filter_bar` with 3 params (no `search`); stale before this card, not introduced here. Out of scope.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE U-01
