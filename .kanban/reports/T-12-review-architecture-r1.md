# T-12 review — architecture

Checked: `git diff build...HEAD`; clippy `-D warnings` clean; no `ResultSet` `.clone()`/`.cloned()` left in `src/ui` outside tests (remaining `.cloned()` hits are profiles, tables, plans, strings).

- src/ui/app/events.rs:462 — `Arc::make_mut` in `set_at` deep-copies the whole set on the UI thread when a sort/filter/aggregate/export thread or a pin still holds the Arc and rows arrive. Mandated by the card scope and it keeps the export file consistent (tested); not a defect. Residual cost only appears while a share is live.
- Scope: only the files the card names changed; no Cargo.toml/lib.rs/mod.rs change; no new abstractions, traits or generics. `set_of` returning `&Arc<ResultSet>` and `.map(|set| &**set)` in ai.rs are the minimal adaptations.
- examples/perf_core.rs: `clone_set_1m` now measures `Arc::clone`, budget 0.01 ms, as the card asks.
- src/ui/app/tests/export.rs: new test `rows_arriving_during_an_export_stay_out_of_the_file` covers the third criterion.

No actionable findings.

VERDICT: accept

KANBAN-DONE T-12
