# F-20 — Search everywhere incl. source text

You implement card F-20 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-20-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Uses the three-part catalog pattern in `src/db/catalog.rs`.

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
`src/db/catalog.rs`, `src/ui/palette.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind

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
# F-20 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green. No Cargo.toml / lib.rs / mod.rs change. Threading rules hold (DB thread owns the client, `std::sync::mpsc`, UI sends one `Search` per database and never blocks).

Note: `architecture.md` lists no F-20 signatures, so there is nothing to diff against. The new public items (`MatchIn`, `SearchHit`, `search_query`, `search`, `Command::Search`, `Event::Search*`, `Editor::reveal`, `Explorer::databases`, palette methods) are all needed. Edits outside the brief's boundaries (`protocol.rs`, `worker.rs`, `editor.rs`, `explorer.rs`, `session.rs`) are unavoidable for a new command and for "open at the match".

## Findings

1. src/ui/app.rs:972-988, src/ui/palette.rs:126-131 — a search keeps running when the palette closes without Esc (Enter/click `OpenHit`) or is reopened (Ctrl+P / Ctrl+Shift+F: `Palette::open()` sets `everywhere = None`, no `CancelSearch`). `App::everywhere` stays `Some`, so the remaining databases are still scanned (LIKE over every `sql_modules.definition`) on a shared server, with the results thrown away. Violates "cancel stops the rest". Fix: `OpenHit` calls `cancel_everywhere()`; `Search` start cancels/replaces cleanly; emit `CancelSearch` whenever the palette leaves everywhere mode while `searching`.
2. src/ui/app.rs:980-987 — `OpenHit` uses `sync_active_tab()` for the profile, but the hit came from `Run.profile_id`. After switching connection tab mid-search the definition is requested on the wrong connection (wrong server, or "not found"). Fix: carry/keep the run's profile id with the hits (or cancel the search on tab switch).
3. src/ui/app/everywhere.rs:21-27 — `all_databases` silently falls back to the current database when the explorer has not listed databases yet; the user sees a single-database search under an ticked "All databases". Minor: show it or load the list first.
4. src/ui/palette.rs:262 / `Everywhere.hits` — `hits` grows unbounded; only the display is capped at `HIT_LIMIT`. A broad term across all databases holds every hit in memory and silently hides everything past 200 with no "more" indicator. Cap the stored vec or show the count.





### test-coverage
# F-20 review — test-coverage (round 1)

`cargo test -q` passes. Findings:

1. src/ui/app/panels.rs:373 (`find_ignoring_case`) and the `OpenHit` → `definition_find` → `reveal` path (app.rs OpenHit arm, panels.rs:359-368) — no test at all. Scope says "Enter opens the definition at the match". Pure helper is not exempt. Bugs uncaught: case folding broken, empty term, no match → `None`, `definition_find` not cleared by a later plain definition request, index off by one, `reveal` never called. Needs: unit tests for `find_ignoring_case` (mixed case, first occurrence, absent, empty term), plus an app test: `OpenHit` sends `Command::Definition` for the hit's db/schema/name, and the arriving definition leaves the editor with a reveal target at the match.
2. src/ui/app/tests/catalog.rs (everywhere test) — "results stream per database" only checks the Command sequence for empty answers. Not covered: hits actually reach the palette per database (accumulate, no clearing between databases); a `SearchFailed` answer is recorded and the search still moves on to the next database (`Err` arm of `search_answered`); stale answers (older `request_id` from a cancelled run, then a new search started) are dropped; `profile_id` mismatch ignored; the run ends (`everywhere = None`, `searching = None`) after the last database. The cancel assertion uses the same id after `everywhere = None`, so it would also pass if request-id matching were deleted.
3. src/ui/app/everywhere.rs:23-37 `start_everywhere` — scope fallback untested: `all_databases = false` must search only the current database (all_databases=false currently untested; a bug searching all would pass); `all_databases = true` with an unloaded tree falls back to the current database; no database at all → nothing sent.
4. tests/live.rs:1523 — comment says "a column name finds its table" but nothing asserts `MatchIn::Column` or `column`. Kind is asserted only for a procedure; view/function/table type codes → `ObjectKind` and the `sys.sql_modules` join are not exercised. Only one database is searched live, so "across chosen databases" has no live check. Add a column hit assertion (table with a distinctive column) and a view/function kind.
5. src/ui/palette.rs — cancel and open paths untested: closing the palette (Esc) while searching must emit `CancelSearch` (`was_searching` logic, palette.rs ~line 195); the Cancel button; `keeps_palette` (Search must not close the palette; if it did, streaming hits would vanish); Enter with an empty term or with no hits must emit nothing; `all_databases` checkbox value reaching `PaletteAction::Search`; clicking a hit row → `OpenHit`; `HIT_LIMIT` cap; Column hit label (`column <name>`) and Name label. The single palette test covers only the Search → OpenHit happy path on a Source hit.
6. src/db/catalog.rs `search_query` test — asserts SQL fragments only (`contains("m.definition LIKE @P1")`, count of `[Sales].sys.objects`); a wrong ESCAPE clause, a dropped `type IN`, or a changed `ORDER BY` would pass. Wildcard behaviour is covered only by one live assertion (`p%search`); `_`/`[` escaping and `\` are unit-tested only as pattern text. Acceptable for the pattern, but `catalog::search` row mapping (`name`/`column`/`source` strings, unknown type error) has no non-live test.




