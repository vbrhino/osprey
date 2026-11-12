# Review brief F-02 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-02 review — code-guidelines (r2)

fmt, clippy -D warnings and cargo test pass.

r1 findings:
- missing-indexes column assertion conditional — fixed: test now seeds a miss in a scratch database, retries, and asserts unconditionally (`mine.expect`, columns, create_index order).
- over-wide comment above locks test — fixed: rewrapped.
- PK `find(..) == None` chain — fixed: `find(..).expect("the primary key")` + `assert_eq!(unused, "0")`.

New defects from the fixes: none. (tests/live.rs ~2917: one `format!` string literal exceeds 100 cols; rustfmt cannot wrap it; taste only.)

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
