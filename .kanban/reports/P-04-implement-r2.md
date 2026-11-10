# P-04 — implement report (r2)

Branch `kanban/P-04`, commit `4e48989` — `P-04: tests pin the placeholder arms and the events the app routes`.
Round 1 (`172b783`, the protocol shapes) was accepted by architecture and code-guidelines; this round
answers the three test-coverage findings. No production code changed.

## Changed

- `src/db/worker.rs` (tests only)
  - `explain_answers_its_own_query_while_plans_are_not_implemented` — `Explain { query_id: 9 }` comes
    back as `QueryFailed { query_id: 9, "not implemented" }`: the kind and the id the UI matches on.
  - `definition_answers_its_own_request_while_definitions_are_not_implemented` — `Definition { request_id: 5 }`
    comes back as `DefinitionFailed { request_id: 5, "not implemented" }`.
  - `notify_fires_once_per_event` — `Command::LoadCatalog { database: "tempdb" }` added between
    `Execute` and `Disconnect`; the existing asserts (2 events, `Disconnected` reached, `notify` == 2)
    now also prove the silent arm sends nothing, notifies nobody and keeps the thread alive.
- `src/ui/session.rs` (tests only)
  - `explorer_events_leave_the_session_unchanged` → `events_the_app_routes_leave_the_session_unchanged`
    (the name now covers what it feeds it), comment widened, and the loop also applies
    `Plan { query_id: id }` — the id of the running query — `Definition`, `DefinitionFailed` and
    `Catalog { objects: [CatalogObject …] }`; the session snapshot must not move.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean, clippy `--all-targets -D warnings` no warnings,
`cargo test -q` → lib `262 passed; 0 failed; 3 ignored` (was 260, +2 new), doc-tests `0`,
`tests/live.rs` `22 ignored` (compiles, never run — no contact with port 1433), examples `2 passed`.

Mutation check on the new LoadCatalog coverage: flipping `Command::LoadCatalog { .. } => true` to
`false` makes `notify_fires_once_per_event` fail (`src/db/worker.rs:711`), reverted afterwards.

## Open

- Unchanged from r1: `allow_write` is not read by the gate and `cancel` is polled by nobody (P-05);
  `Explain` answers "not implemented" (P-06); `Definition` and `LoadCatalog` answer nothing usable
  yet (P-08). The two placeholder tests go when those cards replace the arms.
- Nothing in the UI sends `Explain`, `Definition` or `LoadCatalog` yet — the app cards do.

KANBAN-DONE P-04
