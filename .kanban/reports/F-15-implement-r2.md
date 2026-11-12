# F-15 implement r2

## Changed
- Merged `build` (carries T-13, vendored tiberius with `QueryItem::Info`).
- `src/sql/statistics.rs` (new): `parse_statistics`, `StatsSummary`, `TableIo`; English wording only; parser tests.
- `src/engine/event.rs`: `Event::Messages { query_id, lines }`; `src/ui/session.rs` routes it to the app.
- `src/db/worker.rs`: collects info messages per query (1 MiB cap), sends `Messages` before the end event.
- `src/ui/app/messages.rs` (new): `with_statistics` wrap, `file_messages`, Messages tab view (summary table + totals, raw lines collapsible; raw text only when the parser reads nothing).
- `src/ui/app/{run,view,events}.rs`, `src/ui/app.rs`, `src/ui/tabs.rs`: `IO/Time` toggle in the editor bar (MSSQL), `ResultsTab::Messages`, `Tab.messages`.
- Tests: `src/ui/app/tests/messages.rs` (toggle off sends no SET; fallback to raw), `gate.rs` adjusted (bar now always shows IO/Time on SQL).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

## Open
- Toggle wraps the script as `SET ... ON / GO / script / GO / SET ... OFF` in the sent text; if the script fails mid-way the OFF batch is not sent and the session keeps STATISTICS ON until the next run.
- `Event::Messages`, parser and toggle are not in `architecture.md` (it had no signatures); overseer to record them.
- No live-server run done.

KANBAN-DONE F-15
