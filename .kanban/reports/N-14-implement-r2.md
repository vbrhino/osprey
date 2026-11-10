# N-14 — implement report (round 2)

Branch `kanban/N-14`, commit `5bf9780 N-14: unstar test pins the server in the DELETE key`
(on top of `591d384`, the round-1 commit). Not pushed.

## Rework from the reviews

- architecture: accept, no findings — nothing changed.
- code-guidelines: accept, no findings — nothing changed.
- test-coverage: rework — `unstarring_removes_only_the_one_table` only pinned three of the four DELETE
  key columns: every fixture star was on `example.test`, so a `DELETE` that dropped `server_name = ?`
  still passed.

## Changed files

- `src/store/favorites.rs` (only file touched; test-only change, implementation untouched)
  - fixture is now `(server, database, table)` and adds a fourth star
    `("other.example.test", "master", dbo.Orders)` — same database, schema and name as the unstarred
    table, on another server.
  - expectation now includes `other.example.test/master.dbo.Orders` surviving the unstar, with the
    message "the star of another server, database or schema survives".
  - bug comment above the test extended to name the server case.

With that fixture, a `DELETE` missing any one of the four columns drops a row the assertion still
expects: `server_name` (other server), `"database"` (`model.dbo.Orders`), `"schema"`
(`master.sales.Orders`) or `name` (`master.dbo.*`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt` no changes needed, clippy `Finished dev profile` with no warnings,
`cargo test -q` → 172 passed / 0 failed / 3 ignored (unit), 22 ignored (`tests/live.rs`, needs
`MSSQL_TEST_HOST`), 2 passed (examples). The 5 favorites tests pass. No connection to port 1433.

Note: round 1's mutation checks were run by patching the file and reverting; this round I tried the same
for the `server_name` case and the local arbiter denied that command, so the four-column pinning above is
by construction rather than by a re-run mutation. The previous three mutations (no `OR IGNORE`, DELETE
without `"schema"`, `ORDER BY name`) were verified in round 1.

## Open

- Nothing left on this card. Explorer/UI wiring of the star is N-16; `src/store/history.rs` (N-13) is
  still a stub in this worktree, not my card.

KANBAN-DONE N-14
