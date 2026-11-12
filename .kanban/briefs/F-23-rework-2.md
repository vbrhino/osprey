# F-23 — Schema compare between two connections

You implement card F-23 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-23-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Read-only on both sides; no sync script.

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
new `src/model/schema_diff.rs`, `src/db/catalog.rs`, `src/ui/` (new view), `src/ui/app/**`.

## Acceptance criteria
- [ ] a proc changed on one side is listed with a line diff; whitespace-only differences can be ignored (tested on fixtures)
- [ ] a column type change is shown
- [ ] 5 000 objects compare in under 5 s after fetch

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
# F-23 review — architecture (r1)

Scope: `git diff build...HEAD` (3bdf560). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green.

## Findings

- `src/ui/schema_compare.rs:118` (`file` → `refresh`) and `:151` (checkbox → `refresh`), `:178` — `compare()` of both
  whole schemas, including the LCS line diff of every differing object, runs inside the egui frame. That breaks
  "never block the UI" (architecture.md:3). The card budgets this work at up to 5 s. The in-repo benchmark
  (5 000 procs × 40 lines) already takes ~80 ms release / ~550 ms debug per frame. Real schemas with long procs
  (each LCS can be up to 4 M cells, `MATCH_LIMIT`) freeze the window for seconds, and that happens again on every
  "Ignore whitespace" toggle. Precedent in this repo: sort, filter, aggregate and export go through
  `std::thread::spawn` + an `mpsc` answer + `request_repaint` (`src/ui/app/sort.rs:92`, `filter.rs:265`,
  `aggregate.rs:91`). Fix: run `compare` off the UI thread the same way, tagged with a generation so that a stale
  answer is dropped. An alternative is a cheap "differs?" pass eagerly, with the line diff only for the selected
  object.
- `src/model/schema_diff.rs:69-86` — the full `Vec<DiffLine>` is built for every differing, left-only and right-only
  object, even though only the selected one is drawn. This duplicates the text of the whole schema in memory, on top
  of the two `Vec<SchemaObject>` it already holds. Fixing the item above by diffing lazily removes this too.
- `src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/session.rs`, `tests/live.rs` — these files are outside the brief's
  boundaries (`schema_diff.rs`, `db/catalog.rs`, `src/ui/` view, `src/ui/app/**`). Also, `architecture.md` lists **no**
  F-23 signatures, although the card log says "interface fixed in architecture.md". The additions
  (`Command::ReadSchema`, `Event::Schema{,Failed}`, `SchemaObject`, `schema_query`, `schema`, the
  `ui::schema_compare` types) are the minimum the DB-thread rule requires, and they follow the existing
  `Definition`/`SearchHits` pattern. This is not a defect of the implementation. The overseer should still write
  these signatures into `architecture.md`, so that the design stays the binding source.
- `src/ui/schema_compare.rs:67` — `pub open` is never read outside the module. Make it private, like the other fields.
- `src/ui/schema_compare.rs:10,16,19` — `TITLE`, `IGNORE_WHITESPACE` and `NO_DIFFERENCES` are `pub(crate)` but used
  only inside the module. Only `COMPARE` is used by the tests. Drop the visibility on the other three.

Threading otherwise holds: the reads go to each link's DB thread over its `std::sync::mpsc` channel (`send_to`). They
use the isolated metadata reader (`reader` / `forget_failed_reader`). Request ids drop stale answers. No new traits,
generics or dependencies.




### test-coverage
# F-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` (eb41e82, 30e725a). `cargo test -q schema`: 26 pass; live test ignored without a server.

## Findings

1. `src/model/schema_diff.rs:167-208` (`diff_middle`) — the LCS table and backtrack are never run on a middle that has a common line. Each fixture has a middle of 1×1 (`a_changed_proc…`, `a_real_change…`, `a_column_type_change…`), a middle with no common line (perf test: every line differs, `a` vs `b`), or one above `MATCH_LIMIT`. Head/tail trimming alone passes all of them. — AC1 "listed with a line diff": a wrong LCS index or a flipped `>=` would emit a common line as removed and added (or drop it), and no test would fail. Add a fixture such as `A\nX\nB\nY\nC` vs `A\nP\nB\nQ\nC` that asserts `B` stays `Same` between the changes, plus one with a pure insertion inside a changed stretch.

2. `src/model/schema_diff.rs:370-384` (`a_huge_rewrite_diffs_as_removed_then_added`) — catches no bug. With 3000 distinct lines per side the LCS path gives the same output (every `common` is 0, `>=` picks removed until left runs out, then added), so deleting the `MATCH_LIMIT` fallback leaves the test green. The test name claims to guard the fallback. Use a fixture above the limit that does share lines (e.g. every other line equal), and assert there is no `Same` in the middle.

3. `src/ui/app/tests/schema_compare.rs:714-759` — the comment says swapped sides would fail the test, but it would not: one side holds `SELECT *` and the other `SELECT id`, so swapped answers still draw `≠ dbo.GetOrders`. Both sides also read from the same single connection, so nothing tests the story's point: two connections (TST vs ACC), with each read sent to its own link (`send_to(ask.profile_id, …)` in `src/ui/app/schema_compare.rs:658`). A bug that sends both reads to the active link, or swaps them, passes. Connect two profiles, set the right side to the second one, assert each `ReadSchema` lands on its own worker's channel, and use a left-only object so the drawn `◀` (not `▶`) shows the side.

4. `src/ui/schema_compare.rs:105-113` (`file`) — "an answer of a read that was replaced is dropped" is untested. Press Compare twice, answer the first ids, and assert nothing lists. Without this, a late answer to a first click could pair with a fresh one and show a wrong comparison.

5. `src/ui/app/schema_compare.rs:665-668` — the branch for a connection that closed before the read went out (filed as `not connected`) is untested. If it breaks, the window stays on "Reading left…" forever. Close the link between opening and Compare, and assert the failure line.

6. `src/ui/schema_compare.rs:186-200, 289-303` (`status`, `difference_label`) — pure helpers that are only partly covered. The tests reach `≠` and "Reading left failed" only. `◀`/`▶` and `No differences` / `N differences` are never checked, so a swapped mark or a missing "No differences" after a clean compare would pass. One model-level test over the label and status strings covers this.

AC2 (column type) is covered at model level, and its catalog text form by `tests/live.rs:812` (live, ignored by default). AC3 is covered by `five_thousand_objects_compare_within_five_seconds` (reversed right side catches quadratic pairing).



