# F-20 implement r1

## Changed
- `src/db/catalog.rs`: `MatchIn`, `SearchHit`, `search_query` (name / column / `sql_modules.definition` via LIKE, term as escaped parameter), `search`; unit test.
- `src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/session.rs`: `Command::Search`, `Event::SearchHits`/`SearchFailed`, worker handler, failure mapping.
- `src/ui/palette.rs`: everywhere mode (`open_everywhere`, Ctrl/Cmd+Shift+F), rows `database.schema.object · kind · where`, All-databases checkbox, Cancel, new `PaletteAction`s `Search`/`CancelSearch`/`OpenHit`; unit test.
- `src/ui/app/everywhere.rs` (new), `app.rs`, `app/panels.rs`: one `Search` per database in turn (streams per database; cancel drops the rest and late answers); Enter on a hit opens the definition with the cursor at the first match.
- `src/ui/editor.rs` (`Editor::reveal`), `src/ui/explorer.rs` (`Explorer::databases`): outside listed boundaries, needed for cursor-at-match and "all databases".
- Tests: `src/ui/app/tests/catalog.rs` (sequential asking + cancel), `tests/live.rs` (body string finds proc; `%` not a wildcard).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1194 unit tests pass).
Live: `search_finds_a_string_inside_a_procedure_body` passes on 127.0.0.1:14330.

## Open
- Architecture has no F-20 signatures; public items added are the ones above.
- Scope is current database or all databases the tree has listed (not a per-database picker).

KANBAN-DONE F-20
