# T-12 implement r1

## Changed
- `src/ui/tabs.rs`: `sets: Vec<Arc<ResultSet>>`, `pinned: Vec<(String, Arc<ResultSet>)>`; `pin` shares via `Arc::clone`; test helper `result_set` returns `Arc<ResultSet>`.
- `src/ui/app.rs`: `set_of` returns `Option<&Arc<ResultSet>>`.
- `src/ui/app/events.rs`: `set_at` fills gaps with `Arc::new(default)`, returns `Arc::make_mut` (copy-on-write while a thread holds the set).
- `src/ui/app/{sort,export,aggregate,filter}.rs`: threads take `Arc::clone`, no `ResultSet` clone left in `src/ui` outside tests.
- `src/ui/app/ai.rs`: `result: tab.sets.first().map(|set| &**set)`.
- `examples/perf_core.rs`: `clone_set_1m` clones the `Arc`; budget 2.0 -> 0.01 ms. Release run: median 0.0 ms, ok.
- tests: `sample_set` returns `Arc`; push sites wrapped in `Arc::new`; new `rows_arriving_during_an_export_stay_out_of_the_file` in `src/ui/app/tests/export.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1319 passed, 0 failed).

## Open
- Rows arriving while a thread still holds the set make `Arc::make_mut` copy the set once on the UI thread (inherent to copy-on-write; accepted by the card).

KANBAN-DONE T-12
