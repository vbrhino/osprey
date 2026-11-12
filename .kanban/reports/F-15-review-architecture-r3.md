# F-15 review — architecture, round 3

Checked `git diff build...HEAD` (HEAD 5ea8513, includes merge of build). `cargo fmt --check`, clippy `-D warnings`, `cargo test -q` green.

## Round 2 state
Unchanged since r2 apart from the byte-cap unit test and the off-screen-tab test (tests only) and the merge of build. `Plans::Statistics` in the worker, `collects()` narrowed, `statistics` flag via `Backend::execute` / `Command::Execute`, toggle for MSSQL only: all still as accepted. No new defect from the r4 commits.

## Findings

- src/engine/event.rs:98, src/ui/tabs.rs:58, src/ui/app.rs:85 — integration hazard, not a defect in this facet — `.kanban/architecture.md` "Messages" (merged from build) fixes `Event::Info`/`StatementDone`, `Tab.messages: Vec<TabMessage>` and a `Messages` results tab for A-13. F-15 adds its own `Event::Messages { lines }`, `Tab.messages: Vec<String>`, `Tab.statistics` and `ResultsTab::Messages`. The same names with different types will collide when A-13 lands (duplicate variant, field type clash). `Event::Info` does not exist on `build` yet, so F-15 cannot use it today. Overseer: sequence A-13 first or have the second card reconcile (F-15 parsing the `TabMessage::Info` texts into `statistics`, dropping `Event::Messages`). No rework here.

## Scope / threading
- Boundaries kept: no `Cargo.toml`, `lib.rs`, or foreign module edits; `src/sql/statistics.rs` is pure. DB thread owns the client; channels unchanged; UI does not block.
- No over-engineering: `Collected` is a small struct that carries xml + capped messages.

VERDICT: accept

KANBAN-DONE F-15
