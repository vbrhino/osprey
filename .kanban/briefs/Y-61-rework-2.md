# Y-61 — Type in the tree to jump to an object

You implement card Y-61 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-61-*.md`. Nothing else on the
board concerns you.

## Goal
Design: `~/Agent/ce/mssql-ui/design-type-to-find.md` §2 option A and §6 slice 1. Architecture section "Pointer and speed search", second bullet.

## Pointers
- `src/ui/conn_tree.rs` (panel, where the tree-active flag and overlay live), `src/ui/explorer.rs` (`reveal`, `append_name`, `Contents::keep`), `src/ui/palette.rs` `rank`, `src/ui/app/view.rs` (panel wiring), `app.rs:799` (how the palette reveals today).

## Constraints
- Ranking runs when the query changes, never per frame.
- Reuse `palette::rank` (add the name tiebreak there; the palette benefits too) and `Explorer::reveal`; no second reveal path.

## Boundaries
`src/ui/conn_tree.rs`, `src/ui/explorer.rs`, `src/ui/palette.rs`, `src/ui/app/view.rs`, `src/ui/app.rs` (wiring only), tests.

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

### test-coverage
# Y-61 review — test-coverage (r1)

`cargo test -q`: 2060 passed, 0 failed. Findings below are gaps, not failures.

## Findings

1. src/ui/conn_tree.rs:3187 (`enter_walks_the_hits_and_wraps_at_both_ends`) — Shift+Enter does not prove direction. With 2 hits, "back" from 1/2 and "forward" from 1/2 both land on 2/2. If `MOVES` lost the Shift entries or the order were swapped, plain Enter would consume the key (`consume_key` ignores extra Shift) and the test still passes. AC 2 ("Shift+Enter goes back") is unguarded. Fix: a fixture with ≥3 hits; Enter, Enter, Shift+Enter must land on 2/3.

2. src/ui/conn_tree.rs:3289 (`esc_ends_the_search_and_a_query_hitting_nothing_lights_nothing`) — "lights nothing" is only checked after Esc, where `clear_reveal` has already run. The real bug is a query that goes from a hit to no hit (`paa5` then `z`): if `show` or `rank` left the old reveal in place, the old row stays lit. The `zzz` branch checks `drawn.marks.is_empty()` only, not the lit band. Fix: type `paa5`, then `z` without Esc; assert NO_MATCH and `!lit_at(GBVPAA51)`.

3. src/ui/conn_tree.rs:298 `take_keys` — Backspace is untested. Missing cases:
   - Backspace shortens the query and re-ranks.
   - Backspace to empty clears hits, overlay and light.
   - Esc and Backspace with an empty query are not consumed (the keys must stay free for the rest of the app).
   Any of these could break with no failing test. The scope names Backspace explicitly.

4. src/ui/conn_tree.rs:3321 (`one_keystroke_ranks_once…`) — its comment claims "a frame that only moves between hits ranks nothing", but the test sends no Enter, F3 or arrow. A `hit_changed` path that re-ranks would pass. Fix: after the typed frames, send Enter and assert `ranks` is unchanged.

5. Perf AC, "frame p95 within the tree budget" — no test or harness exists. Only the ranking counter is covered. Typing with 10 000 objects also builds a `Hit` (2 `String` clones + span) for every hit (`rank(.., usize::MAX)`), and nothing measures that cost. Add a budget test, or mark the AC explicitly unmet.

6. src/ui/explorer.rs:588 `loaded_objects` — a new pub function with no unit test. Ordering rule: current database first, "the rest in the order the server listed them". `rotate_left` puts the databases before `current` after those following it, so for [A, B, C] with current=B it yields B, C, A, not B, A, C. The existing test uses only 2 databases and cannot see this, so the code and its docstring disagree and no test says which is right. Also untested: unloaded databases skipped, `current` absent or `None`.

7. src/ui/conn_tree.rs:166 / 280 — the fallback to `active` and the scope reset are untested. The scope test sets `active: Some(1)` but clicks a profile row, so the `self.scope.or(active)` path is never exercised without a row click. A click on blank panel space (sets `scope = None`, `tree_active = true`) must fall back to the active tab's connection. Also untested: a scope whose link has no object tree (`Tree::Objects` guard in `speed_scope`).

8. src/ui/explorer.rs:683 — the `type to find` tooltip on the object filter box is in the scope but has no test (hover, then assert the text). Likewise untested: the explorer's own filter box inside the tree, with the panel tree-active, must not start a search. The app test covers only the connection filter box.

9. src/ui/palette.rs:790 (`a_dotted_query_names_the_schema_and_the_name`) — covers only a full `schema.name`. Typing `dbo.` (empty name part; `classify` with an empty query hits every object in the schema as Prefix) and `.paa` are common mid-typing states and are untested. They show whether the span is `None` and the overlay counts are sane.

10. src/ui/app/tests/speed_search.rs:130 (`typing_with_the_editor_focused…`) — a click in the editor also clears `tree_active`, so it cannot tell the `text_edit_focused` guard from the tree-active clearing. It passes even if the guard is deleted. The guard is isolated only by the filter-box test (:177), which is fine; this one is redundant with the grid test (:151), and each only asserts "no overlay". Low value; keep one or make the editor case start tree-active with the editor focused through the keyboard.

## Acceptance coverage

| AC | Covered by | Gap |
|---|---|---|
| click then `paa5` lights `GBVPAA51`, label highlights `PAA5` | conn_tree `typing_in_the_panel_lights…` | none (the app-level test asserts only the overlay and the listed name) |
| Enter → 52, Enter wraps → 51, Shift+Enter back, `1 / 2` | conn_tree `enter_walks…` | direction (1) |
| `dbo.paa` by `schema.name`; current database first | palette unit + conn_tree `the_current_database…` | 6, 9 (the test uses `pay.paa`, fine) |
| editor focused / grid click: no search | app tests | (10) |
| Esc ends; no-match shows the line, lights nothing | conn_tree `esc_ends…` | 2, 3 |
| perf: one ranking per char; p95 | `ranks` counter | p95 missing (5), Enter does not rank (4) |




