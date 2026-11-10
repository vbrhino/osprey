# P-08 — implement report (r2)

Branch `kanban/P-08` (worktree `.worktrees/mssql-ui/P-08`), commit `32d3dfd` —
`P-08: r1 reviews — catalog order proven on a non-alphabetical table, live DefinitionFailed, borrowed
definition text`. Only `tests/live.rs` changed (+75/−19). `src/db/worker.rs` untouched: architecture and
code-guidelines accepted the arms, no actionable finding against them.

## Findings from the r1 reviews, and what answers them

| Review finding | Now |
| --- | --- |
| test-coverage: catalog test asserted `dbo.t` columns `id`,`name`, which are also alphabetical — a catalog sorting by name still passes | `create_live_reordered_objects` creates `dbo.o (b int not null, a int not null)` and the view `dbo.v_o AS SELECT o.b, o.a FROM dbo.o`; the test asserts `dbo.o` → `Table, ["b","a"]` — declared order, which is not the alphabetical one. `dbo.t` → `["id","name"]` is still asserted (the AC's own object). |
| test-coverage: no live `DefinitionFailed` — the `Err` arm of the Definition arm is only covered for "not connected" | new live test `an_object_that_is_not_there_fails_the_definition_it_was_asked_for`: `Definition` for `dbo.no_such_object` in `mssql_ui_live` (a database that exists, so this is "no such object", not "no such database") → `DefinitionFailed { request_id: 3, message }` with the same request_id and the object named in the message. |
| test-coverage (minor, optional): nothing asserts a `View` kind in the catalog | same test asserts `dbo.v_o` → `ObjectKind::View, ["b","a"]` — kind as the server types it, not guessed. |
| code-guidelines: `definition_text` clones its text | returns `&str` borrowed from the event; the test binds the `Event` in a local so the borrow outlives the assertion. |
| code-guidelines: `..` in `Event::Definition` / `Event::Catalog` patterns ignores nothing | dropped; every field is named. |

New helper `object_of(objects, schema, name) -> Option<(ObjectKind, Vec<&str>)>` so the three catalog
assertions read as one comparison each and fail with the whole catalog in the message.

Objects the new test creates (`dbo.o`, `dbo.v_o`) are named apart from the other live tests' `dbo.t` /
`dbo.v`, so the tests running in parallel never drop an object another one is reading.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no diff, clippy `-D warnings` no warnings, `319 passed; 0 failed; 3 ignored` (lib, 322
listed), `tests/live.rs` `43 ignored` (42 → 43, the new live test), examples `2 passed`. No server was
contacted; port 1433 untouched.

Note on the counts: the lib target lists 322 tests here (311 in the r1 report and in the overseer's
verify log). `src/` is unchanged by this card — the earlier number came from a build of another tree
(`build` = `eff0269`, P-14, not an ancestor of this branch); the shared `CARGO_TARGET_DIR` is
`~/.cache/mssql-ui-target`.

## Open

- **P-07's `definition_query` still builds a `CREATE TABLE` without commas between its columns**
  (`STRING_AGG(CHAR(10) + QUOTENAME(c.name) + …, N'')` — separator `N''`). The AC's two strings are both
  present, so the live definition test passes, but the script is not executable as it stands.
  `db/catalog.rs` is outside P-08's boundaries; left for the overseer.
- Nothing wired yet: no caller sends `Definition` or `LoadCatalog` — editor F12, explorer "Script
  definition", completion and quick search (P-16, P-17, P-18).
- A catalog load is not cancel-aware, like `Explore`: a large database holds the DB thread until it
  answers. Caching is out of scope for this card (the app's job).

KANBAN-DONE P-08
