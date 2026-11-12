# Review brief F-01 — facet: architecture

You review ONE facet of card F-01. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want named diagnostic queries one keystroke away, so that I see activity and blocking without writing DMV queries.

## Scope

- `src/diag/` (header parser, bundled list via `include_str!`, user dir loader)
- `diagnostics/mssql/activity.sql`, `diagnostics/mssql/blocking.sql`
- palette entries `Diagnostics: <title>` for the active engine

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] header parsed (title, engine, needs, delta-key); a test runs `Kind::check_read_only` on every bundled script and fails on any that is refused
- [ ] choosing `Diagnostics: Activity` opens a tab bound to the active profile titled `Activity` and runs it; on a read-only profile it runs without override
- [ ] activity: session, login, host, program, database, status, command, wait type, wait ms, blocked by, CPU, reads, open tx, statement text, `is_me` (from `sys.dm_exec_sessions`, `sys.dm_exec_requests`, `sys.dm_exec_sql_text`); a `WAITFOR DELAY` in a second session appears (live test on 14330)
- [ ] blocking: head blockers first, waiters indented in a `chain` column (recursive CTE over `blocking_session_id`, sleeping head blockers via `sys.dm_exec_input_buffer`); live test with a held `UPDATE` in a second session
- [ ] a permission error shows `needs <needs>` from the header; a user `.sql` in `<data dir>/diagnostics/mssql/` appears without restart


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

# F-01 review — architecture (r1)

Scope checked: `git diff build...HEAD` (3 commits). Files touched stay inside the brief's boundaries (`src/diag/*`, `src/lib.rs`, `diagnostics/**`, `src/ui/palette.rs`, `src/ui/app/**`, `tests/live.rs`); no `Cargo.toml` change. `architecture.md` fixes no `diag` signatures, so the public surface (`Diagnostic`, `parse`, `load`, `user_dir`, `explain_failure`, `Palette::set_diagnostics`, `PaletteAction::Diagnostic`) is judged on need: each is used. Run goes through the normal gate (`App::run`), no new threads or channels, DB thread still owns the client. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green.

## Findings

- `src/diag/mod.rs:8-18` + `:43-73` — `BUNDLED` drops the engine directory (`diagnostics/mssql/…` becomes just `"activity"`), and `parse` falls back to the caller's `engine` when no `engine:` header line is found. With `Kind::Redis`/`Kind::Elastic` the marker is `#`, so the `-- …` header of the mssql scripts is never read and both scripts come back as Redis/ES diagnostics titled `activity`/`blocking`. `load(Kind::Redis, None)` therefore returns two T-SQL scripts. — It breaks `load`'s documented contract ("the scripts of `engine`") and the architecture's per-engine library (`diagnostics/<engine>/`, Redis/ES scripts are the next cards). Today only `Caps::palette == false` for Redis/ES hides it; the first Redis diagnostic card would list T-SQL in the Redis palette and send it to Redis. Fix: carry the `Kind` in each `BUNDLED` entry (`(Kind::Mssql, "activity", include_str!(…))`) and filter on it in `load`; add the missing case to the existing test (`load(Kind::Redis, None)` is empty).
- `src/diag/mod.rs:91-94` — `user_dir()` hard-codes `ProjectDirs::from("", "", "mssql-ui")` a second time; `store/db.rs:140` owns the same root privately. — Two sources of truth for `<data dir>`; a rename or test override of one leaves diagnostics looking elsewhere than the store. Minor: derive both from one helper (out of this card's boundaries, so note for the store owner or accept as is).
- `src/ui/app/diag.rs:29-32` + `src/ui/palette.rs:49-50` — `PaletteAction::Diagnostic` carries the title and `open_diagnostic` re-resolves it with `find` by title. A user script whose title equals a bundled one (or another user script) is listed twice and both rows open the first match. — Minor; acceptable for now, but the identity should be the file (engine + name), not the display title, once user scripts are common.

Not findings: file reads in `diag::load` happen on the UI thread only on Ctrl+P and on a choice — the same discrete-user-action rule `architecture.md` grants the store (§ Threads, line 59), never per frame. `explain_failure` re-parsing the running tab's text on `QueryFailed` matches "a permission error names the header's `needs`" without adding state.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
