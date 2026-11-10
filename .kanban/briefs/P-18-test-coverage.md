# Review brief P-18 — facet: test-coverage

You review ONE facet of card P-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want completion, quick search, go-to-definition and Script definition to use the current database's catalog, and the explorer to toggle confirm-writes, so that these features work together.

## Scope

- `src/ui/app.rs`: catalog cache, actions, tests
- `src/ui/explorer.rs`: context menu entries `Script definition` (objects) and `Confirm writes` (databases)

## Out of scope

- tabs (P-24): a definition opens in the editor for now

## Acceptance criteria

- [ ] on `ContextChanged`: `LoadCatalog` for the database unless cached for that `DbKey`; `Catalog` events fill the cache; the editor and palette get the current database's objects
- [ ] Ctrl+P opens the palette; `SelectTop` → editor text `select_top_sql` and run; `Definition` → `Command::Definition`; `InsertName` → inserted at the editor cursor
- [ ] `GoToDefinition` resolves the identifier in the catalog (schema optional; `dbo` first) and sends `Definition`; unknown → status `not found: <name>`
- [ ] a `Definition` answer replaces the editor text (P-24 moves it to a new tab); `DefinitionFailed` → status in red
- [ ] explorer: `Script definition` on objects → `ExplorerAction::ScriptDefinition` → `Definition`; `Confirm writes` (checked when on) on databases → `SetConfirmWrites { database, on }` → stored for that database


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-18 review — test-coverage, round 2

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test -q`: 546 passed, 0 failed.
Round-1 findings 1–7 and 9 are resolved by the tests in `ab11ee1`; finding 8 is resolved for `Script definition` (leaf and table row) and only half resolved for `Confirm writes` (see 1).

## Findings

1. `src/ui/app/tests/catalog.rs:735-768` (`a_tree_database_menu_turns_confirm_writes_of_its_database`) — the click only goes from unchecked to checked. The AC part "checked when on" (`explorer.rs:290`, `on` read from `frame.confirm_writes.get(name)`) is never exercised from the checked state. A checkbox that always emits `on: true`, or one reading the wrong map key (which defaults to false), passes. The test comment claims "reading the check wrong" is covered; it is not. Fix: after the first click, right-click `reporting` again, click `Confirm writes`, assert the store holds `Some(false)`. Or seed `reporting = true` in the store first and assert the click turns it off.
2. `src/ui/app.rs` `Event::UseFailed` arm, `pending.database == *database` — only the matching database is tested (`a_catalog_the_worker_cannot_read_is_asked_for_again`). A `UseFailed` for another database (a failed `Use database` click while a catalog is in flight) must not clear the marker. Dropping the guard sends a duplicate `LoadCatalog` and no test fails. Low.
3. `src/ui/app.rs` `editor_cursor` — the fallback "end of buffer when egui holds no cursor" is untested: no test inserts a name from the search after the buffer was replaced (definition / select-top) without a click in the editor. Low. One case: answer a `Definition`, Ctrl+P, Ctrl+Enter, then assert the name is at the end.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
