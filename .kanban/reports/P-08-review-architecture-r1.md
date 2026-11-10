# P-08 review r1 — architecture

Scope checked: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs` (card scope). `fmt`, `clippy -D warnings`, `cargo test -q` pass (live tests ignored, need a server).

- Signatures match `architecture.md`: `Command::Definition`/`LoadCatalog`, `Event::Definition`/`DefinitionFailed`/`Catalog`/`UseFailed`, `catalog::definition`/`catalog::catalog`. No new public API, no new abstractions or traits.
- Threading intact: both arms run on the DB thread against `connection.client`, answer through `uplink.send`, no blocking added to the UI. The arms mirror `Explore` and `UseDatabase`.
- Acceptance: not connected gives `DefinitionFailed("not connected")` (unit test). A catalog error becomes `UseFailed { database, message }` (live test). Not connected on `LoadCatalog` also gives `UseFailed`, which is consistent and not silent.
- Live tests cover table and view definitions and the catalog column order, run from a tempdb session.

Findings: none actionable.

Notes (no action):
- `tests/live.rs` adds a `LIVE_SETUP` mutex for the parallel-test race. This is a test-only fix, within the card's `tests/live.rs` scope.

VERDICT: accept

KANBAN-DONE P-08
