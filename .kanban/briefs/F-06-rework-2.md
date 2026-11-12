# F-06 — Auto-refresh a result; compare with previous run

You implement card F-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Generic refresh and delta for result tabs (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/ui/app/**`, `src/ui/tabs.rs`, a pure `src/model/delta.rs`.

## Acceptance criteria
- [ ] minimum 10 s; a hidden tab sends nothing; a failed run stops the loop and shows the error (tested with a fake clock)
- [ ] a read-only profile refreshes only gate-approved scripts
- [ ] waits with two snapshots 30 s apart give non-negative deltas (tested on data, live check optional)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# F-06 review — architecture (round 1)

Scope: `git diff build...HEAD` (8 files). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Layering, threading and files touched are fine: pure `model/delta.rs`, UI state in `ui/app/refresh.rs`, run goes through the existing DB-thread channel, no new traits or generics.

## Findings

1. `src/ui/app/refresh.rs:73-78, 253` — changed cells are computed (`Refresh::changed`) but never drawn. The only reader is the `"{n} changed"` label in `show_refresh_menu`. No grid or `view.rs` code reads it. Scope and architecture.md:1255 both say changed cells are highlighted for one cycle. This is a missing feature, not taste. Fix: pass `changed` for the active tab to the grid renderer and tint those cells. Clear it on the next run (`send_refresh` already does).
2. `src/ui/app/refresh.rs:107-121` — architecture.md:1254 says a hidden tab stops the refresh. Here a hidden tab keeps its `Refresh` and resumes when shown again, with a stale `next_at`, so it fires at once with no stop. Nothing is sent while hidden, which meets the acceptance criterion. If "stops" is the contract, drop the refresh when the tab is not active. Otherwise document the pause semantics. Low severity.
3. `src/ui/app/refresh.rs:178-185` — `start_refresh` reads `self.query_sql` for the script, a field global to the app and not per tab. With several tabs, `query_sql` can belong to another tab's last run, so the refresh may run the wrong script. The tab's own sql should be the source (as `tab.editor.text` or a per-tab record). Medium.

## Not findings
- Minimum 10 s is enforced in `Refresh::new` (`MIN_EVERY`).
- The gate check requires `check_read_only` and `Gate::Run { allow_write: false }`, so a read-only profile refreshes only approved scripts.
- A failed run removes the refresh and the tab's status shows the error.
- Compare clamps negative deltas to zero.





### test-coverage
# F-06 review — test-coverage (r1)

`cargo test -q` passes. Findings:

1. src/ui/app/tests/refresh.rs (whole file) — no test for "changed cells highlighted one cycle". `Refresh::take_in` computing `changed` and `send_refresh` clearing it are never asserted. Breaking either (never populated, never cleared, stale across cycles) passes. Also `Refresh.changed` is read only for the "N changed" count in `show_refresh_menu`; no grid code consumes it (grep: no other reader). The highlight itself is therefore missing or untestable; the pure part (`take_in` → `changed`, cleared on next send) needs a test.
2. src/ui/app/tests/refresh.rs:~118 — read-only criterion has only the negative case (`UPDATE` refused). A bug that stops every refresh on a read-only profile (e.g. `unasked` always false) passes. Add: read-only profile + a SELECT script → run is sent. Also missing: script that passes `check_read_only` but whose gate asks (Production confirm) → stops with `REFRESH_NEEDS_THE_GATE`.
3. src/ui/app/refresh.rs `send_refresh` — `REFRESH_CONNECTION_CLOSED` branch, the `busy` retry branch (confirm open / session running → nothing sent, refresh kept) and `Status::Running` → nothing sent are untested. A bug sending a second run while one is in flight would pass.
4. src/ui/app/run.rs `start_run(refresh=true)` — contract "leaves query log, results area and override untouched" untested. A regression that records every refresh in history or consumes the write override passes.
5. Stop — no test that stopping (`refreshes.remove`) ends the loop; the stop path lives inside `show_refresh_menu` (UI), so extract/test a `stop_refresh`-style helper or assert via `refresh_step` after removal. Acceptance names "stop button".
6. src/model/delta.rs — `Delta::Fraction` path (float inputs, float counter reset, `trimmed` rounding), mixed int/float cells, and `i64` overflow in `checked_sub` have no test. Non-negativity for float columns (the "non-negative deltas" criterion) is only proven for integers.
7. src/model/delta.rs `text_columns_pass_through_and_null_numbers_stay_null` — name and comment claim a NULL numeric cell stays NULL, but no assertion covers that (`delta`/`per s` = None when `now` is NULL). Either test it or fix the claim; the first half only checks `compare` returns None.
8. src/model/delta.rs `changed_cells` — no test for identical sets (empty result), differing columns (returns empty), or a key column not in the sets (positional fallback). Only the happy/moved-row case is covered.
9. src/ui/app/tests/refresh.rs:~96 `a_hidden_tab_...` — covers an inactive tab only; the "tab closed loses its refresh" `retain` is untested.




