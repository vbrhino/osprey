# A-11 implement r1

## Changed
- `src/db/worker.rs`: explorer (`Explore`), `Definition`, `LoadCatalog` and `Health` run on a second ("reader") connection, opened lazily from the same config, moved with `USE` into the main connection's current database, dropped after a failed read. The user's session (ROWCOUNT, SHOWPLAN_*, TEXTSIZE) is never touched or reset.
- `src/ui/link.rs`: `Link.session_set: SessionSet` (pub, new — outside the listed boundaries, needed to hold chip state) tracks `SET ROWCOUNT n` / `SET SHOWPLAN_* ON|OFF` of sent scripts; `chip()` text. Unit test added.
- `src/ui/app/run.rs`: `send_run` feeds the script to `session_set`.
- `src/ui/app/view.rs`: status line shows the chip (warn colour) when non-default.
- `src/ui/app/connection.rs`, `src/ui/conn_tree.rs`, `src/ui/app/tests/mod.rs`: Link initialisers.
- `tests/live.rs`: two live tests (ROWCOUNT 2, SHOWPLAN_XML ON → explorer lists all databases).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1072 passed). Live suite vs 127.0.0.1:14330: 58 passed.

## Open
- Chip is derived from scripts sent by the editor (not read from the server); a server-side reconnect resets the session without clearing the chip until the link is reopened. Explain-path SET not tracked.
- No UI test of the chip rendering.

KANBAN-DONE A-11
