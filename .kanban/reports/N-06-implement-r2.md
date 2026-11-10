# N-06 — implement report (round 2)

## Changed

- `src/db/catalog.rs` only (44 insertions, 37 deletions). Commit `b15ae4a` on `kanban/N-06` (not pushed).

## Rework (test-coverage verdict: rework)

| Finding | Fix |
|---|---|
| Schemas test did not pin the type-code filter or its correlation | test now asserts `IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')` and `o.schema_id = s.schema_id` |
| Catalog views not proven qualified with the database (Objects used `contains("[Sales]")`, Columns asserted nothing) | Objects and Columns tests now assert `sql.matches("[Sales].sys").count() == 2`; the ODD-name test asserts the same count of `[odd]]'b;c].sys` for all three nodes |
| `quote_ident` tests used names with at most one `]` | added `quote_ident("a]]b") == "[a]]]]b]"` and `quote_ident("]x]") == "[]]x]]]"` |

Mutation-checked each new assertion (mutate → run → revert, isolated target dir): unqualified `JOIN sys.schemas`
→ 2 tests fail; unqualified `FROM sys.columns` → 2 fail; `o.schema_id = s.schema_id` broken → 1 fails;
`Function` dropped from `KINDS` → 1 fails; `replacen(']', "]]", 1)` → 1 fails.

## Also taken from the two accepting reviews

- `children` no longer uses `Row::get` (a panic there kills the DB thread that owns the client): a private
  `text(row, column)` uses `try_get::<&str, _>`, SQL NULL → `""`, a conversion error → the message. Matches
  AC "an error becomes its message".
- Columns parameter reuses the already-quoted database: `format!("{db}.{}.{}", …)` — no second `quote_ident`.
- `type_codes_in(&[ObjectKind])` instead of a generic iterator; call sites `&KINDS` and `&[*kind]`.
- `KINDS` doc now states the coupling a new `ObjectKind` variant has to keep (architecture finding).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `cargo test -q` → lib 103 passed / 0 failed / 2 ignored (8 of them
`db::catalog`), live target 6 ignored, example target 2 passed. No server contacted.

Run with `CARGO_TARGET_DIR=$HOME/.cache/mssql-ui-target-N06` after `cargo clean -p mssql-ui` — see the
hazard below; in the shared target dir the same command first reported 111 tests with **no** catalog tests,
i.e. it executed another worktree's binary.

## Open

- **Board hazard (not this card):** `.cargo/config.toml` points every worktree at one
  `build.target-dir` (`~/.cache/mssql-ui-target`) and several cards build there at the same time. Cargo
  then treats a sibling worktree's artifacts as fresh for this one, so `cargo test` can run a binary
  without this card's tests. Worth a per-worktree target dir in the board's tool config.
- N-09 handoff (per the plan, `children` is covered live there): create a table with `nvarchar(50)` null,
  `varchar(max)` not null, `decimal(18,2)` null, `int not null` and assert those four detail strings
  exactly, in `column_id` order; `Columns` on a missing object → `Ok(vec![])`; `Schemas` on a nonexistent
  database → `Err` carrying the server message; NULL detail → `""`.
- `Command::Explore` / `Event::Explored` still absent from `db/protocol.rs` (N-07); nothing calls
  `children` yet.

KANBAN-DONE N-06
