# P-18 — App: catalog, completion, quick search, definitions

You implement card P-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire the catalog, completion, palette and definitions into `src/ui/app.rs`, plus the two explorer entries.

## Constraints
- Catalog cache: `HashMap<DbKey, Vec<CatalogObject>>`, filled only from events.
- Explorer: the `ScriptDefinition` and `SetConfirmWrites` variants and the `confirm_writes` argument of
  `show`, exactly as in `architecture.md`.

## Boundaries
`src/ui/app.rs`, `src/ui/explorer.rs` (the two menu entries and the action variant).

## Acceptance criteria
- [ ] on `ContextChanged`: `LoadCatalog` for the database unless cached for that `DbKey`; `Catalog` events fill the cache; the editor and palette get the current database's objects
- [ ] Ctrl+P opens the palette; `SelectTop` → editor text `select_top_sql` and run; `Definition` → `Command::Definition`; `InsertName` → inserted at the editor cursor
- [ ] `GoToDefinition` resolves the identifier in the catalog (schema optional; `dbo` first) and sends `Definition`; unknown → status `not found: <name>`
- [ ] a `Definition` answer replaces the editor text (P-24 moves it to a new tab); `DefinitionFailed` → status in red
- [ ] explorer: `Script definition` on objects → `ExplorerAction::ScriptDefinition` → `Definition`; `Confirm writes` (checked when on) on databases → `SetConfirmWrites { database, on }` → stored for that database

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# P-18 review — test-coverage, round 2

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test -q`: 546 passed, 0 failed.
Round-1 findings 1–7 and 9 are resolved by the tests in `ab11ee1`; finding 8 is resolved for `Script definition` (leaf and table row) and only half resolved for `Confirm writes` (see 1).

## Findings

1. `src/ui/app/tests/catalog.rs:735-768` (`a_tree_database_menu_turns_confirm_writes_of_its_database`) — the click only goes from unchecked to checked. The AC part "checked when on" (`explorer.rs:290`, `on` read from `frame.confirm_writes.get(name)`) is never exercised from the checked state. A checkbox that always emits `on: true`, or one reading the wrong map key (which defaults to false), passes. The test comment claims "reading the check wrong" is covered; it is not. Fix: after the first click, right-click `reporting` again, click `Confirm writes`, assert the store holds `Some(false)`. Or seed `reporting = true` in the store first and assert the click turns it off.
2. `src/ui/app.rs` `Event::UseFailed` arm, `pending.database == *database` — only the matching database is tested (`a_catalog_the_worker_cannot_read_is_asked_for_again`). A `UseFailed` for another database (a failed `Use database` click while a catalog is in flight) must not clear the marker. Dropping the guard sends a duplicate `LoadCatalog` and no test fails. Low.
3. `src/ui/app.rs` `editor_cursor` — the fallback "end of buffer when egui holds no cursor" is untested: no test inserts a name from the search after the buffer was replaced (definition / select-top) without a click in the editor. Low. One case: answer a `Definition`, Ctrl+P, Ctrl+Enter, then assert the name is at the end.



