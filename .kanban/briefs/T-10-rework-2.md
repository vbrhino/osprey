# T-10 — TabSource

You implement card T-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Review of Z-06.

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
`src/ui/tabs.rs`, `src/ui/app/**`, tests.

## Acceptance criteria
- [ ] no `.table`, `.key` or `.index` field on `Tab`
- [ ] opening the same table, key or index twice still focuses the existing tab (existing tests)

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
# T-10 review — architecture, round 1

Findings:
- 43 files `src/**/*.rs-E` (~18.6k added lines, e.g. `src/ui/app/tabs.rs-E`, `src/ui/app/tests/tabs.rs-E`) are committed in 755f0e5 — BSD `sed -i ''` backup leftovers, not source. Nothing the card names; "nothing else changes" is violated, and the repo gains 43 duplicate stale copies of modules. Remove them from the commit (`git rm`), keep only the `.rs` edits.
- `src/ui/tabs.rs` `index_mut()` — public accessor beyond the four the card lists (`table`, `table_mut`, `key`, `index`). Needed by the existing callers (search.rs, view.rs), so acceptable; note only.

Checked, no finding:
- `Tab` has no `.table`/`.key`/`.index` field; grep finds no remaining field access.
- `TabSource` enum, accessors and `sync_table` demotion to `Free` are the minimal form; no extra traits or generics.
- `open_table`/`open_key`/`open_index` still focus an existing tab (same lookups via accessors).
- Only `ui/tabs.rs` and its `ui/app` callers/tests change; no Cargo.toml/lib.rs/mod.rs change; no threading change.
- `cargo clippy --all-targets -- -D warnings` clean.





### code-guidelines
# T-10 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all pass.

Findings:
- `src/ui/app/**/*.rs-E` (42 files, ~18k added lines) — `sed -i ''` backup files committed in 755f0e5 (`git ls-files | grep -- '-E$'`) — pure repo pollution: duplicate pre-change sources, diff unreviewable. Remove with `git rm` (and consider ignoring `*-E`).
- `src/ui/app/run.rs:438-441` — `sort_table_tab` clones the whole `TableQuery`, mutates it, then rebuilds `TabSource::Table(table)` — the new `table_mut()` makes this a borrow: `let Some(table) = self.tabs.active().table_mut() else { return }; table.cycle_order(column);`. Needless allocation + the only new direct `TabSource` construction outside tabs.rs/tests, so it also drops the new `use crate::ui::tabs::TabSource` import in run.rs.
- `src/ui/app/view.rs:611-620` — `Clear` arm uses two `if let` (`table_mut`, `index_mut`) on a now-exclusive enum; a `match &mut tab.source` (as done in the `Remove` arm just above) is the idiomatic, consistent form. Taste-level.



