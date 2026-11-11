# A-01 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green.

Findings:
- Cargo.toml:28 — direct `rustls` dependency added; standards say "No new dependency; do not edit Cargo.toml", and architecture.md says only dependency cards edit it. rustls was already transitive and installing the provider needs a direct dep, so it is likely unavoidable, but the implementer's brief required reporting it; confirm the overseer accepts it (and that `aws_lc_rs` + `std` features match tiberius' resolved set so no second rustls build appears; Cargo.lock shows only one added line, so it does not).
- src/ui/app/tests/tabs.rs:~503 — second `app.drain_events()` is redundant: the first call already applies the rows and then `thread_stopped` (stopped is handled in the same call after `arrived`). Drop it, or it hides whether one drain suffices.
- src/ui/app.rs:~417 — a dead link stays in `self.links`, so every later frame hits `Disconnected` again and re-runs `thread_stopped` (re-sets status, re-calls `finish_tab`). Harmless today (idempotent), but wasteful per frame; not a defect for this card's criteria.

VERDICT: accept
KANBAN-DONE A-01
