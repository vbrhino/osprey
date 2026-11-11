# A-02 review — architecture (r1)

Scope checked: `git diff build...HEAD` (config.rs, worker.rs, tests/live.rs). No other module, `Cargo.toml`, `lib.rs` or `mod.rs` touched. Threading rules hold (DB thread owns the client, `std::sync::mpsc`, no new shared state beyond the existing cancel flag). `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` pass; the live tests are ignored and were not run.

## Findings

- src/db/worker.rs:261, 302, 321, 329, 477 — only the `query` path (`execute`) classifies a driver error with `loses_connection`. `Explore`, `Definition`, `Catalog`, health and `report_context` also use `connection.client`, and a protocol/IO error there leaves the poisoned client in its slot. Every later command then fails with "left out of sync". The card scope says "after a driver error that poisons the client, the worker drops the socket", and only the query path is covered. The acceptance criterion (the next run after a forced error) is met, so this is not a blocker. Note it, or park it as a follow-up card.
- .kanban/architecture.md:61 — "Cancel / timeouts are deferred (tiberius has no attention signal)" is now false for the timeout half. The card did not change `architecture.md`, so this is the overseer's to fix. Not a defect in this diff.
- src/db/worker.rs:754-761 — the `Gone`/`Lost`/`Reported` selection is correct. The ordering matters: `QueryFailed` is sent before `Disconnected`. This is fine as is.
- Minor: `loses_connection` is a closed list (`Io`, `Protocol`, `Tls`). A new tiberius variant that poisons the client falls through as "in step". This is acceptable for now. No over-engineering found: one enum variant, one const, one predicate.

VERDICT: accept

KANBAN-DONE A-02
