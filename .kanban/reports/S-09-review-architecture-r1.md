# S-09 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` pass. Scope holds: only ui/link, ui/app/**, ui/settings, tests; no Cargo.toml/lib.rs/mod.rs change. Signatures match architecture.md (`Backend::health(&self)`, `show_health`). Threading ok: send-only on std mpsc, no blocking.

Findings:
- tests/uat/sql.rs:176-180 — the new `the_health_pill_lists_the_figures_of_the_server` was inserted between the comment "a tab runs on the connection it was made for…" and `two_connections_side_by_side`; that comment now heads the health test's comment block and is detached from its test — misleads readers; move the new test above the comment.
- src/ui/link.rs:162 — `HealthPoll` struct is an extra public type beyond the card's `Link.health: Option<Health>`; justified (pending/asked_at/failed), but `pub` fields on a struct only app code uses could be `pub(crate)`-scoped; taste only, no action required.
- src/ui/app/health.rs:50 — `apply_health` takes `Event` and matches `_` for the failure arm; any other event would silently count as failure. Only called from the two Health arms, so safe today; taste.

No defects in this facet.

VERDICT: accept
KANBAN-DONE S-09
