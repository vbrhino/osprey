# Review brief Y-21 — facet: test-coverage

You review ONE facet of card Y-21. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with many schemas I do not care about, I want to hide schemas and star the ones I use, so that the tree shows what I work in first and the rest only on demand.

## Scope

- store migration 8 `schema_marks` + `Store::schema_marks` / `Store::set_schema_mark`
- `Link::schema_marks`, `TreeCtx::schema_marks`, `ExplorerAction::SetSchemaMark`
- schema context menu: Favorite schema / Remove favorite, Hide schema / Unhide schema
- database body order: ★ Favorites, favourite schemas, `Other schemas (n)` (only when a favourite schema exists), `Hidden (n)`

## Out of scope

- filtering in the catalog SQL
- profile export/import of marks
- Redis/ES trees
- hiding whole databases

## Acceptance criteria

- [ ] store test: marks round-trip per (server_name, database, schema); setting `None` removes the row; a second mark replaces the first; another server_name sees none
- [ ] store test: migration 8 on a v7 file keeps its rows and `user_version` becomes 8
- [ ] kittest: `Hide schema` on a schema sends `SetSchemaMark { mark: Some(Hidden) }`; the app writes it and the schema moves under a collapsed `Hidden (1)` branch at the bottom of its database, without a new catalog request
- [ ] kittest: under `Hidden (n)` a schema's menu offers `Unhide schema`, which sends `mark: None` and the schema is back in the list
- [ ] kittest: with one favourite schema, it is listed first with the star, and every other visible schema is under a collapsed `Other schemas (n)` branch; with no favourite schema there is no such branch
- [ ] kittest: a starred table in a hidden schema still shows under ★ Favorites
- [ ] a store write that fails leaves the tree as it was and shows the error where favourites show theirs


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

# Y-21 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Tests were not re-run; judged by reading.

Criteria covered by a test that would fail on regression: store round-trip/replace/None/other server (`a_second_mark_replaces_the_first`, `removing_a_mark_removes_only_that_schema`, `schema_marks_are_read_per_server_and_per_database`), v7 migration, Hide/Unhide kittests incl. no `Explore` resend, favourite-first + `Other schemas (n)` + no branch without favourite, starred table in hidden schema, failing write leaves tree + status line.

## Findings

1. src/ui/explorer.rs `schema_menu` (~l.778-815) — the favourite entries are untested. `the_schema_menu_marks_a_schema_hidden_and_back` only clicks `Hide schema` / `Unhide schema`; it only checks that `Favorite schema` is *listed*. Nothing clicks `★ Favorite schema` (expects `Some(Favorite)`) or `Remove favorite` on a favourite schema (expects `None`). A swapped mark, or an inverted `(mark != Some(Favorite)).then_some(..)`, passes every test. This is the only path that creates a favourite schema from the UI.

2. src/ui/explorer.rs `show_schemas` — order "Hidden (n) at the bottom" is not asserted. The favourite test checks favourite above `Other schemas`; the hidden test has no favourite. No test draws favourite + other + hidden together and checks `Hidden` sits below `Other schemas`. Reordering the two `CollapsingHeader` blocks passes everything. Card scope names this order explicitly.

3. src/ui/explorer.rs `show_schemas` — `!other.is_empty()` guard untested. With a favourite and no unmarked schema, no empty `Other schemas (0)` branch may appear. No test covers it.

4. src/ui/app/panels.rs `reload_favorites` — rewritten, only the old path partly tested. New behaviours with no test: (a) `schema_marks` read fails → error text `schema marks are not shown: …`, favourites still loaded; (b) stars read fails → marks still loaded (old code left the link untouched on any failure; the existing `store_that_reads_no_favorites` test does not assert marks either way); (c) both fail → favourites error wins. A regression that drops marks on a stars failure, or the reverse, is uncaught.

5. src/store/favorites.rs `schema_marks` — the "unknown mark word is skipped" branch (`SchemaMark::parse` → `None`) is untested. The `CHECK` constraint makes it unreachable from `set_schema_mark`, so either test it with a row inserted past the check (or drop the CHECK for a forward-compat reason) or accept it; today it is dead-ish, unverified code. Low severity.

6. src/ui/explorer.rs — marks are keyed per database in the tree (`schema_mark(marks, database, schema)`), but no explorer test has two databases with the same schema name and a mark on only one. A lookup that ignores `database` passes. Store test covers the keying; the tree lookup is uncovered. Low severity.

7. src/ui/app/tests/panels.rs `a_schema_mark_the_store_refuses_leaves_the_tree_as_it_was` — only the `Some(Hidden)` (INSERT) write fails; the trigger for DELETE (`unmark_refused`) is installed but never exercised. An Unhide whose failure is swallowed would pass. Add a second action with `mark: None`.

## Test-quality notes (no action needed)
- No test is trivia or duplicate; `the_filter_box_leaves_a_schema_in_its_branch` guards a plausible bug (filter surfacing hidden schemas).

Findings 1 and 2 leave card behaviour (favourite menu path; hidden-at-bottom order) with no failing test.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
