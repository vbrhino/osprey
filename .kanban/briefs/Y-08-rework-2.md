# Y-08 — ES search: show where each hit matched

You implement card Y-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner problem: an ES index search returns hits where the user sees no match. The search
(`src/es/index_query.rs` `console`) is a `simple_query_string` over `fields: ["*"]` with
`default_operator: and`: a hit can match in a field the grid does not show, in a `.keyword`/sub-field,
on an analysed token (hyphens and underscores split terms), split across fields, or after the first line
or 256 characters of a cell (`display_text` in `src/ui/grid.rs`). The user must see why each hit matched.

## Constraints
- With search text the request adds `"highlight": {"fields": {"*": {}}, "require_field_match": false,
  "fragment_size": 80, "number_of_fragments": 1, "pre_tags": ["\u0001"], "post_tags": ["\u0002"]}` (or
  equivalent markers that cannot occur in data); without search text no highlight.
- The reply parser (`src/es/reply.rs`) keeps the per-hit highlight: field name + fragment.
- The result grid of an index tab gets a first column `match` when the search is non-empty:
  `<field>: <fragment>` with the matched part shown strong/accent (markers never shown). Hover shows all
  highlighted fields of that hit. Without search text there is no `match` column.
- A cell whose field is highlighted is drawn with an accent background, so a match in a visible column
  is visible at a glance.
- Do not change which documents match (the S-01/S-04 search rules stay: one box, AND of words, lenient).

## Boundaries
`src/es/index_query.rs`, `src/es/reply.rs`, the index tab's grid feed and `src/ui/grid.rs` drawing of the
match column/highlighted cells, tests. No change to the console tab or SQL/Redis.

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

## Acceptance criteria
- [ ] test: a search body with text carries the highlight block; without text it has none
- [ ] test: reply parsing keeps field and fragment per hit, markers mapped to ranges
- [ ] live ES: a document matching only in a field not shown by default gets a match column naming that field
- [ ] live ES: a term matching after the first line of a value is shown in the match fragment
- [ ] kittest: matched cells are drawn with the accent background; no markers appear in any cell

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
# Y-08 review — architecture (r1)

Scope judged: `git diff build...HEAD` (6489849, d2b562d, ddca29b). Files touched match the card's boundaries
(`es/index_query.rs`, `es/reply.rs`, `ui/grid.rs`, `tests/live_es.rs`); no `Cargo.toml`/`mod.rs`/`lib.rs`
change; no new `pub` item (all new items `pub(crate)`); parsing of highlights runs in `shape` on the ES
worker thread, no new channels or blocking in the UI. `cargo fmt --check` and clippy clean; `cargo test -q`
1541 passed, 1 failed (`ai::runner::tests::output_resets_the_idle_timeout`, timing test outside this card).

## Findings

- `src/es/reply.rs:183` (+ `src/ui/grid.rs:651`, `:884`) — the `\u{1}`/`\u{2}` markers are stored as data
  in the `ResultSet` and stripped ad hoc only in the grid's Ctrl+C / TSV paths. Every other consumer of the
  set gets them raw at HEAD: Copy as (IN-list, INSERT, Markdown, JSON via `App::copy_set_as` →
  `model::copy_as`, `src/ui/app/export.rs:201`), file export (`model::export`), and the cell viewer
  (`src/ui/app/export.rs:260`). — Invisible control characters land in the clipboard, in exported files
  and in the viewer, which the card forbids ("markers never shown"). The fix also needs one owner: put a
  single strip helper next to `MATCH_START`/`MATCH_END` and apply it wherever a `MATCH_TYPE` cell leaves the
  grid (copy_as, export, viewer, grid copy), instead of one private copy per call site (an uncommitted
  edit in the worktree already adds a third copy in `export.rs` for the viewer only).
- `src/ui/grid.rs:421` and `:600` — `matched_columns` and `show_match` each call `match_lines` for every
  visible row every frame (fresh `String`/`Vec` per line, `format!` of each line, linear column-name search
  per field). — Breaks the rule "the UI never formats a cell"; cheap at ~30 visible rows but it is parsing
  work that `shape` on the worker could do once. Low priority; acceptable if kept, but do not grow it.
- `src/ui/grid.rs:7` — the engine-neutral grid (shared by SQL, Redis, ES) now imports `es::reply` and
  switches behaviour on the magic type name `"es_highlight"`. — Couples the generic grid to one engine.
  Minor; if the constants and `match_lines` moved to `model::result` (a column kind for marked text) the
  grid would stay engine-agnostic. Not a rework reason on its own.



