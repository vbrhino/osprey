# P-22 — implement report (r2)

Rework round 2: one finding from the test-coverage review (architecture and code-guidelines accepted,
no findings). Production code unchanged; the fix is the missing atomicity test.

## Changed files

- `src/store/tabs.rs` — +25 lines, tests module only. Nothing else touched; `Cargo.toml` untouched.

## Finding fixed

**test-coverage:** no test for "in one transaction" — dropping `unchecked_transaction()` and using plain
`execute` calls kept all four tests green.

Added `a_save_that_fails_halfway_leaves_the_tabs_saved_before_it`:

- saves one tab (`kept`), then installs a `BEFORE INSERT ON tabs WHEN NEW.title = 'bad'` trigger that
  `RAISE(ABORT, 'no tab called bad')`;
- `save_tabs(&[ok, bad])` over the existing row → asserts it returns `Err` naming the trigger;
- asserts the store still holds exactly the previous tabs, both through `rows()` (raw table dump) and
  through `tabs()`.

Mutation-checked: replacing `unchecked_transaction()` with the bare connection (DELETE + INSERTs without
a transaction) makes this test fail on the row dump — the old tab is gone and only `ok` is written. With
the transaction in place the rollback restores it.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0. clippy `Finished`, no warnings. `cargo test -q`: 342 passed, 0 failed, 3 ignored (unit
tests, now 5 in `store::tabs`), plus the integration suites (43 ignored live-target tests, 2 passed).

## Tests now on the card

| Test | Bug it catches |
|---|---|
| `save_tabs_replaces_the_tabs_saved_before` | saving appends instead of replacing |
| `save_tabs_numbers_its_rows_from_zero_in_the_given_order` | positions 1-based, gapped or reversed |
| `tabs_returns_the_saved_tabs_by_position` | read ordered by title instead of position |
| `saving_an_empty_list_clears_the_saved_tabs` | empty list treated as nothing to save |
| `a_save_that_fails_halfway_leaves_the_tabs_saved_before_it` | save not run in one transaction |

## Open / notes for review

- `ORDER BY position` still cannot be proven by a test: `position` is the table's INTEGER PRIMARY KEY,
  i.e. the rowid, so a bare scan already returns position order. The clause stays — it states the intent
  and survives a change of key.
- Commits on `kanban/P-22` (not pushed): `5443bb2 P-22: Store: saved editor tabs`,
  `ced9cde P-22: test that a failed save keeps the tabs saved before it`.

KANBAN-DONE P-22
