# Y-58 review — architecture, round 1

Scope checked: `git diff build...HEAD` = `examples/perf_load.rs` (new) + `Cargo.toml` (+4). Clippy `--examples -D warnings` clean. Default run: 5 JSON lines, ~1.6 s. 4 example unit tests pass.

Findings:

- `Cargo.toml:50-52` — `[[example]] perf_load test = true` is outside what the card names. It follows the file's own rule ("examples default to test=false") and matches the other perf examples. Needed so the example's tests reach `cargo test`. Not a defect; the overseer should note it when accepting.
- `examples/perf_load.rs` (rss_open_close, startup_1k_100k, idle_repaints lines) — the card says "same JSON line shape as perf_frames". Only the two frame scenarios carry `n/median_ms/p95_ms/max_ms/budget_ms`. The others carry `scenario` plus scenario-specific keys. Matches the Y-48 original and the data each scenario measures; a frame shape would carry no meaning there. Report-only; no change needed.
- `.kanban/architecture.md:1093` — the Performance bullet still lists only `perf_core` and `perf_frames`. Out of scope (the overseer edits it), so not a card defect.
- Threading: link scenarios use fake worker threads over `std::sync::mpsc`; real-link scenario is opt-in via `PERF_ONLY`. No UI-blocking path added to the app. No public-API or `src/` change.
- No over-engineering found. The `Scenario` struct with `in_default_run`, `selected()` and `parse_runs()` are small, tested, and carry the card's one new requirement.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE Y-58
