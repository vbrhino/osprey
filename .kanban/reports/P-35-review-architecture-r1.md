# P-35 review — architecture (r1)

Checked: `git diff build...HEAD`, fmt/clippy `-D warnings` clean, `cargo test -q` 512 passed (4 ignored), 0 build warnings.
Diff is moves plus `mod`/`use`/`pub(super)`/const-visibility lines; tests/mod.rs only gains imports. app.rs 231 lines, holds exactly the listed items. No other module touched, no new abstractions.

Findings:
- src/ui/app/run.rs:149 — `apply_action(ProfileAction)` (connect/save/delete dispatch for the connection manager) sits in run.rs; its concern is connection.rs (calls connect/save/delete/reload_profiles). Grouping by concern is the card's point: a card wiring profiles would miss it. Minor, not a defect against the ACs.

VERDICT: accept
KANBAN-DONE P-35
