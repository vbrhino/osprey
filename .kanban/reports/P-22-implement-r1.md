# P-22 — implement report (r1)

## Changed files

- `src/store/tabs.rs` (only file touched; was a stub with a module doc) — 150 insertions

## What it does

- `SavedTab { title, sql }` — `#[derive(Clone, Debug, PartialEq)]`, exactly as in `.kanban/architecture.md`.
- `Store::tabs(&self) -> Result<Vec<SavedTab>, StoreError>` — `SELECT title, sql FROM tabs ORDER BY position`.
- `Store::save_tabs(&self, tabs: &[SavedTab]) -> Result<(), StoreError>` — one `unchecked_transaction`
  (the store hands out `&Connection`, so `transaction()` on `&mut self` is not available):
  `DELETE FROM tabs`, then one `INSERT` per tab with position `0..n`, then commit. An empty list
  deletes everything and inserts nothing.
- Private helper `row_to_tab`. No public items beyond the architecture's signatures; no new dependency;
  `Cargo.toml` untouched.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0: clippy `Finished` with no warnings; `cargo test -q` → 341 passed, 0 failed, 3 ignored
(unit tests, incl. the 4 new ones in `store::tabs`), plus the integration suites (43 ignored live-target
tests, 2 passed).

## Tests (mutation-checked)

| Test | Bug it catches | Mutation check |
|---|---|---|
| `save_tabs_replaces_the_tabs_saved_before` | saving appends instead of replacing → closed tabs come back | drop the `DELETE` → fails |
| `save_tabs_numbers_its_rows_from_zero_in_the_given_order` | positions from 1, or reversed → gaps / wrong slot | positions `1..n+1` → fails; reversed numbering → fails |
| `tabs_returns_the_saved_tabs_by_position` | read ordered by title instead of position | `ORDER BY title` → fails |
| `saving_an_empty_list_clears_the_saved_tabs` | empty list treated as "nothing to save" | early return on empty → fails |

## Open / notes for review

- **Atomicity is not covered by a test.** With `title`/`sql` both `TEXT NOT NULL` and Rust `String`s,
  no input can make an `INSERT` fail, so a partial write is not reachable from the public API. The
  transaction is there because the architecture asks for it; it is visible in the code, not asserted.
- **`ORDER BY position` cannot be proven necessary by a test**: `position` is the table's INTEGER
  PRIMARY KEY, i.e. the rowid, so a bare table scan already comes back in position order. Removing the
  `ORDER BY` keeps all four tests green (verified). The clause stays — it is what the schema's meaning
  of "by position" is, and it survives a future change of key.
- Nothing else on the board touched; `store/mod.rs` already declared `pub mod tabs;`, and no caller
  exists yet (the tabs UI is P-23).

Committed on `kanban/P-22`: `5443bb2 P-22: Store: saved editor tabs` (not pushed).

KANBAN-DONE P-22
