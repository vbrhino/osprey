# P-32 — Fix: table definition fails on the primary-key line (error 8120)

You implement card P-32 of the board in `.kanban/`. Read the card `.kanban/*/P-32-*.md`. Nothing else on the
board concerns you.

## Goal
`definition_query` in `src/db/catalog.rs` fails on the server for every object:
`Column 'sys.indexes.name' is invalid in the select list because it is not contained in either an aggregate
function or the GROUP BY clause` (8120). The primary-key `OUTER APPLY` aggregates the key columns with
`STRING_AGG` but also selects `i.name`. Group by `i.name` there. Make the two failing live tests pass.

## Boundaries
Only `src/db/catalog.rs`. If a pure test pins the SQL text, update it to the fixed text.

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every test catches a plausible bug: name it in a one-line comment above the test. Do not delete or weaken
  an existing test; the failing live tests are the specification.
- Small targeted edits; commit after each step so a timeout keeps the progress.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```
All green. The live suite runs against the local container on 127.0.0.1:14330. Never connect to a server on
port 1433: on this machine it is a tunnel to a client's server.
Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# P-32 review — architecture (r1)

Diff: `git diff build...HEAD` — `src/db/catalog.rs`, `src/ai/runner.rs`.

- src/ai/runner.rs:630-642 — idle-timeout test retimed (300 ms→1 s, sleeps 0.15→0.4 s) in a module the card never names; unrelated to definitions. Scope says nothing else changes. Belongs in its own card.
- src/db/catalog.rs:207,225-228 — `OBJECT_DEFINITION(OBJECT_ID(@P1))` replaced by an `OUTER APPLY` on `sys.sql_modules`, a second change to the definition query. Card scope: only the missing `GROUP BY i.name`; "any other change to the definition or catalog queries" is out of scope. Not needed to fix error 8120. If the live acceptance tests really required it, the card must be re-scoped or the change split out and justified; as delivered it is undeclared scope growth. It also adds one more `{db}`-qualified reference (test count 7→8).
- .kanban/architecture.md:299 — public doc comment of `definition_query` still says `OBJECT_DEFINITION`; stale if the sql_modules change stays. Signature itself is unchanged (OK).
- `GROUP BY i.name` fix itself (catalog.rs:224) is minimal and correct; signature, threading and module boundaries untouched; no new abstractions.




