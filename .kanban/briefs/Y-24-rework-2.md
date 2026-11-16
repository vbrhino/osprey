# Y-24 — One object list per database, filter across all schemas

You implement card Y-24 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-24-*.md`. Nothing else on the
board concerns you.

## Goal
Today the tree asks schemas × 4 queries (one per kind per schema) and the filter only narrows lists already
loaded, so a table in an unopened schema cannot be found. One query per database loads every object with its
schema, kind and row count; the tree derives everything from it; the filter searches it.

## Constraints
- Load (E2 condition from the owner: no extra load on the database): ONE query per database expand, replacing
  the schemas + schemas×4 queries; row counts come from `sys.partitions` metadata in that same statement
  (`SUM(rows) WHERE index_id IN (0,1) GROUP BY object_id`, LEFT JOIN). Never `COUNT(*)`, never
  `sys.dm_db_partition_stats` (needs VIEW DATABASE STATE). A refresh is only on user action, as now.
- `Item` gets no new meaning; add `DbObject` and the protocol variant from architecture.md; the worker answers
  `Node::Contents` with it. Type codes as `catalog.rs` already maps them (`U`, `V`, `P`/`PC`, `FN`/`IF`/`TF`/
  `FS`/`FT`).
- The explorer keeps per database `Vec<DbObject>` sorted (schema, kind, name) plus derived per-schema counts,
  computed once on arrival, never per frame. Filter results are cached as `Vec<u32>` indices and recomputed only
  when the filter text or the list changes (Performance rules). Match: case-insensitive substring on `name`
  and on `schema.name`; highlight via `LayoutJob` background in `theme::bracket_fill()`.
- Until Y-25 lands, keep today's kind branches but fill them from the per-database list (no query).
- Columns stay `Node::Columns`, lazy.
- Row count text: `0`–`999` as is, `48.2k`, `1.3M`, `2.1B`; weak colour, right-aligned within the fixed row.

## Boundaries
`src/db/catalog.rs`, `src/db/protocol.rs`, `src/db/worker.rs` (the answer), `src/ui/explorer.rs`, `src/ui/conn_tree.rs`
(only for the root row), `tests/live.rs`, and their tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# Y-24 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. The brief has no `## Standards` section; judged against its facet text (idiomatic Rust, no dead code, no `#[allow]`).

## Findings

1. src/ui/explorer.rs:740 — `#[allow(clippy::too_many_arguments)]` on `show_objects` (9 params) — the brief forbids silencing clippy. The cause: `window`, `range` and `filtering` encode one choice (all of a kind's objects, or its hits) in three arguments, and `show_kinds` computes a dummy `0..0` window when not filtering. Pass one value, e.g. `enum Rows { All(Range<u32>), Hits(Range<usize>) }`, or compute `index_of`/`rows` in `show_kinds`; drop the allow. **Real defect.**
2. src/db/catalog.rs:159-208, src/ui/explorer.rs:473-475, src/ui/conn_tree.rs:1302 — `Node::Schemas`/`Node::Objects` and their `children_query` branches are no longer produced by any production code (only tests/live.rs and unit tests); the explorer keeps an empty match arm for them. Dead in production; the card scope says "no longer asked" but does not say keep. Remove them with their tests, or leave a one-line justification (live tests of the old queries) — taste, not rework.
3. src/db/worker.rs:~528-568 — the `Contents` arm and the generic arm repeat the read / `forget_failed_reader` / `checked` failure sequence. Fold the failure path (`ExploreFailed` + `checked`) into one place. Minor.
4. src/ui/explorer.rs:481-492 — `show_contents` only unpacks `Node::Contents` (let-else with silent `return`) and forwards to `show_schemas`. `show_children` already knows the node; pass the database name directly or inline. Minor.
5. src/ui/explorer.rs:242-245 — `for at in 0..self.schemas.len()` indexing `self.schemas[at]` twice; destructure `Self { schemas, hits, .. }` and `for schema in schemas.iter_mut()`. Minor.
6. src/ui/explorer.rs:1201-1208 — `kind_index` duplicates the order of `KINDS` (and `ObjectKind`'s new `Ord`). Could be `KINDS.iter().position(..)`, or `kind as usize` if the enum is `repr`-ordered. Minor; compile-checked exhaustiveness is a fair reason to keep it.
7. src/ui/explorer.rs:333 — `objects.clone()` of the whole database list on every `Contents` event (thousands of objects), plus a second sort pass in `Contents::new`. `apply(&Event)` forces a borrow; acceptable once per database, but worth noting for the large-database case this card targets. Not a defect.

## Verdict
Only finding 1 is a defect against the brief.




