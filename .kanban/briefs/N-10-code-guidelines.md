# Review brief N-10 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
