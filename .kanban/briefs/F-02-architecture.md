# Review brief F-02 — facet: architecture

You review ONE facet of card F-02. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want the usual SQL Server health queries bundled, so that locks, waits and index advice are one click away.

## Scope

- `diagnostics/mssql/{locks,open-transactions,waits,index-usage,missing-indexes}.sql`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] locks: grouped by session, resource type, object/index name, mode, status with a count (`sys.dm_tran_locks` × `sys.partitions`/`sys.objects`, `GROUP BY`); WAIT rows first
- [ ] open transactions: start time, age, log bytes, database, last statement, sleeping, `is_me` (`sys.dm_tran_session_transactions`, `sys.dm_tran_active_transactions`, `sys.dm_tran_database_transactions`) plus `log_reuse_wait_desc` per database
- [ ] waits: `sys.dm_os_wait_stats` without benign waits (a fixed exclusion list), `delta-key: wait_type`; missing indexes: improvement measure `avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`, a `create_index` column with equality, then inequality columns, then INCLUDE, plus the engine start time; index usage: left join from `sys.indexes`, `unused` when reads = 0 and updates > 0 except PK/unique
- [ ] each script passes the gate test and runs on 14330 with its columns (live test per script)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-02 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (Diagnostic library), clippy `-D warnings` clean, diag unit tests pass (12).

Scope: five new files under `diagnostics/mssql/` (header `title/engine/needs`, `delta-key` only on waits), five `BUNDLED` entries in `src/diag/mod.rs`, test adjustments, live tests. No other module, `Cargo.toml` or `lib.rs`/`mod.rs` touched; no new abstractions, traits or threading changes.

Findings:

- `src/diag/mod.rs` / `src/ui/app/tests/diag.rs` — the existing tests used "Locks" as the example user script; renamed to "Mine" because the bundled title now collides. Necessary, in scope. No action.
- `diagnostics/mssql/locks.sql:17-22` — object/index names resolve only for the current database (`DB_ID()` guard), so locks in other databases show `object`/`index` NULL. Acceptable for a DMV-based script (sys.objects is per database); `database` column is present so rows stay interpretable. Not a defect.
- `diagnostics/mssql/index-usage.sql:16` — `last_read` ignores `last_user_lookup`. Cosmetic; criteria do not name it.

No actionable architecture defects: file layout, header format, gate compatibility (bundled-script gate test covers all seven), engine keying and `delta-key` usage match the Diagnostic library section.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
