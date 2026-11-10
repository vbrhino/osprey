# P-04 — implement report (r1)

Branch `kanban/P-04`, commit `172b783` — `P-04: protocol shapes for allow_write, explain, definition, catalog and cancel`.

## Changed

- `src/db/protocol.rs`
  - `Command`: `Execute` gains `allow_write: bool`; new `Explain { query_id, sql, actual }`,
    `Definition { request_id, database, schema, object }`, `LoadCatalog { database }`.
  - `Event`: new `Plan { query_id, xml }`, `Definition { request_id, text }`,
    `DefinitionFailed { request_id, message }`, `Catalog { database, objects }`
    (`objects: Vec<CatalogObject>`, from P-07's `db::catalog`).
  - Field order and types are exactly `architecture.md`; `Command` stays non-`Debug` (a derived one
    would print the `ConnConfig` password), `Event` keeps `Debug` — `CatalogObject` already derives it.
- `src/db/worker.rs`
  - `WorkerHandle.cancel: Arc<AtomicBool>`, created in `spawn_with_connect_timeout` (so both `spawn`
    and the timeout variant used by the tests carry it).
  - `Execute` arm binds `allow_write: _` — ignored for now.
  - Placeholder arms: `Explain { .. }` → `QueryFailed { query_id, "not implemented" }`,
    `Definition { .. }` → `DefinitionFailed { request_id, "not implemented" }`,
    `LoadCatalog { .. }` → no event, loop continues.
- `src/ui/session.rs` — `Plan`, `Definition`, `DefinitionFailed`, `Catalog` added to the arm that
  changes nothing (the app routes them); no reducer behaviour.
- `src/ui/app.rs` — compile fix only: `allow_write: false` in the run request, `cancel:` in the test
  `WorkerHandle` literal, `Command::Execute { .. }` patterns in two tests widened with `..`.
- `tests/live.rs` — compile fix only: `allow_write: false` in the two `Command::Execute` literals.

No new tests: the brief says data shapes only, and every variant is exercised by the cards that give
it behaviour. Existing tests were only widened so they still compile.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean, clippy `--all-targets -D warnings` no warnings,
`cargo test -q` → lib `260 passed; 0 failed; 3 ignored`, doc-tests `0`, `tests/live.rs`
`22 ignored` (compiles, never run — no contact with port 1433), examples `2 passed`.

## Open

- Behaviour is deliberately absent: `allow_write` is not read by the gate and `cancel` is polled by
  nobody (P-05); `Explain` answers "not implemented" (P-06); `Definition` and `LoadCatalog` answer
  nothing usable yet (P-08).
- `Event::Plan.xml` is `Vec<String>` of raw showplan XML; parsing is `model::plan` (P-19), the worker
  never touches it.
- Nothing in the UI sends `Explain`, `Definition` or `LoadCatalog` yet — those are the app cards.

KANBAN-DONE P-04
