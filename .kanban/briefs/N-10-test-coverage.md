# Review brief N-10 — facet: test-coverage

You review ONE facet of card N-10. You do not fix anything; you do not commit.

## The card
## Story

As the app, I want one local SQLite file with a versioned schema, so that profiles, history and favorites survive restarts and later cards can add tables safely.

## Scope

- `src/store/db.rs`: `StoreError`, `Store`, `open_default`, `open`, `open_in_memory`, `conn`, migrations, tests

## Out of scope

- queries on the tables (N-11, N-13, N-14)

## Acceptance criteria

- [ ] `open_default` uses `directories::ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`, creating the directory; no data dir → `NoDataDir`
- [ ] opening sets `journal_mode=WAL` (file only), `foreign_keys=ON`, `busy_timeout` 2 s
- [ ] migration 1 creates the three tables of `architecture.md` (`profiles`, `history` with the unique key and an index on `(server_name, database, last_run)`, `favorite_tables`) and sets `user_version = 1`
- [ ] opening an existing store does not re-run a migration (data survives a reopen of the same file)
- [ ] a store with a `user_version` newer than this build knows is refused with a clear error, not silently used


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
