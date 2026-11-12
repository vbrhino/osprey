# A-08 — Safety settings keyed by profile

You implement card A-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: the context reports `server_name: "3f8c564d71ed"` (container id); settings are keyed on `SERVERPROPERTY('ServerName')` + database (`src/db/worker.rs:46`, `src/store/db.rs:45-72`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. To simulate a
dropped or half-open connection, put a small local TCP proxy (a thread with two sockets) in front of 14330 or
16379 inside the test and kill it. Reference probes of the reviewer (read them, do not copy blindly):
`/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/probe/src/`.
- Live and UAT: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/store/*`, `src/ui/app/**`, `src/ui/run_gate.rs`, tests.

## Acceptance criteria
- [ ] test: two profiles with the same ServerName do not share the setting
- [ ] test: `USE other; DELETE …` uses `other`'s setting
- [ ] history and favourites may stay server-keyed (note it in the report)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# A-08 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (1306 passed).

Findings
- src/ui/app/run.rs:344-349 — confirm dialog names `context.database` (the database the run started in), but the gate may have fired on a `USE other` piece judged by `other`'s setting — the dialog says "master" while `other`'s setting asked; the user confirms against the wrong database name. Gate::Confirm carries no database; return/derive the judged database for the dialog.
- src/ui/app/run.rs:553-561 vs :88-95 — `confirm_writes_on` (bar/state) looks up the `link.confirm_writes` map case-sensitively, `confirm_writes_of` uses ignore-ascii-case, store lookup is NOCASE. Three case rules for one setting; `USE PROD` after a tree toggle on `prod` is judged correctly, but the bar can disagree. Make `confirm_writes_on` delegate to `confirm_writes_of(profile_id, context.database)`.
- src/ui/app/script_pieces.rs (new file, `mod` line in src/ui/app.rs:1281) — architecture.md assigns `ui/app/*.rs` to P-35/Q-xx cards and names no `script_pieces`; a new module + a second T-SQL token walker beside the classifier. Needed for the card's `USE` criterion, but note it as outside the assigned file list (architecture.md also still documents `confirm_writes(&DbKey)` / `db_settings(server_name, database)`; update at merge).
- src/ui/app/run.rs:195-224 — `gate_for` falls back to `decide(.., current)` when the script has no pieces and for non-Mssql kinds: fine. `confirm_writes_of` on a store error silently uses the env default (`Err(_)` swallowed) while `load_confirm_writes` reports `settings_error`; minor inconsistency, acceptable.
- Schema: migration 5 drops all server-keyed settings (only panel rows kept). Acceptable per test; env default re-applies on next `ContextChanged`. Dev/prod settings of existing users are reset — worth a line in the card notes.

Notes (criteria)
- Two profiles, same ServerName: covered (store test + gate tests). `USE other; DELETE` uses `other`: covered (gate.rs:654-674).
- History and favourites stay keyed by `DbKey { server_name, database }` (unchanged, per card).
- Threading: no change; all work on the UI thread, store calls are sync as before.





### test-coverage
# A-08 review — test-coverage (r1)

cargo test -q: green.

Criteria: (1) two profiles same ServerName → `gate.rs:610` `two_profiles_with_the_same_server_name_do_not_share_confirm_writes` + store test; (2) `USE other; DELETE` → `gate.rs:650`. Both present and would fail on the old behaviour. Third criterion (history/favourites stay server-keyed): no code touched them; note it in the report.

## Findings

- src/ui/app/tests/gate.rs:650 — `USE other; DELETE` test only runs on a Dev profile where `other` has a stored row. The new `confirm_writes_of` fallback (`Some(Ok(None)|Err) => self.sensitive(profile_id)`) is untested: no test that on a Production/Acceptance profile an unvisited, never-stored `USE other; DELETE` asks (card scope: "stored OR the environment default"). Return `false` there and every test stays green; a write to an unvisited prod database then runs unconfirmed.
- src/ui/app/run.rs:`gate_for` loop — no gate-level test of a mixed script. Missing: (a) write on the starting database with confirm on, then `USE off_db` → must still ask; (b) `USE on_db` first, then a read-only `SELECT` → must not ask. Both break if the loop returns `first`/last piece instead of "first Confirm wins", or if pieces are mis-attributed. Only the first-statement-is-USE shape is tested.
- src/ui/app/run.rs:`confirm_writes_of` — the `link.confirm_writes` cache branch (shown wins over store, case-insensitive name match) has no test. A `USE PROD` against a cached `prod` entry, or cache-vs-store precedence, can regress unseen. Second half of the gate test sets `master` via the cache but `other` only via the store, so the cache path for the USE target is never hit.
- src/ui/app.rs/run.rs plan path (`gate_for` now used for the actual-plan request, replacing the inline `decide`) — no test that an actual-plan request with `USE other; DELETE` is judged on `other`. Behaviour changed in this card, untested.
- src/ui/app/script_pieces.rs:`unquote` — doubled-quote handling (`[a]]b]`, `"a""b"`) and `"quoted"` ident form untested; only `[other]` and bare word are. A wrong target name silently judges the write on a nonexistent database (setting None → env default), so the bug hides.
- src/ui/app/script_pieces.rs tests — missing edges: `USE x;` with trailing semicolon followed by statements (the `index += 1` branch); script that is only `USE x` (empty pieces → fallback `decide(.. current)`); untokenisable script (single piece in context, "for the gate to refuse"); lowercase `use`. Each is a distinct branch with no failing test.
- src/ui/app/script_pieces.rs:`pieces` helper uses `Box::leak` to build `&'static str`s — test noise, leaks per call; compare `String` instead. Minor.
- src/store/db.rs:`a_version_four_file_drops_server_settings_and_keeps_panel_rows` — good, but only covers a profile-less v4 file; no check that a row for profile id 1 can be written after migration (PK/NOT NULL shape). Covered indirectly by the fresh-store tests; not a defect.
- src/ui/app/tests/gate.rs:610 — test uses `Environment::Dev` for both profiles, so it does not exercise `load_confirm_writes` default-storing per profile (two Production profiles sharing a server name must each store their own default). Add one with Production.

## Notes for the report
- History and favourites remain server-keyed (not touched).



