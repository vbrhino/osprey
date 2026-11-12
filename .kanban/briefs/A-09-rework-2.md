# A-09 — Privacy sweep: Redis secrets, AI context, history retention

You implement card A-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: `CONFIG GET requirepass` returns the password in the grid on read-only; the AI prompt always carries server, database and last error (`src/ai/context.rs:292-293`); history is never pruned.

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
`src/kv/reply.rs` or worker, `src/ai/*`, `src/store/history.rs`, `src/ui/settings.rs`, tests.

## Acceptance criteria
- [ ] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [ ] test: a non-local provider prompt carries no server name or error text by default
- [ ] test: entries older than the retention are pruned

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
# A-09 review — architecture facet, round 1

Checked: `git diff build...HEAD` (13 files, no Cargo.toml/lib.rs/mod.rs changes). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: clean.

## Findings

1. src/ui/app.rs:325-327 — a failed `prune_history` is written into `store_error`, which means "the store is not usable". `store_error.is_none()` gates keychain writes and deletes (src/ui/app/connection.rs:417, 453), and `save` returns early on it when `store` is None. A prune failure (locked file, disk full) therefore makes the keychain password step of profile save/delete behave as "no store", although the store opened fine. A housekeeping failure should not change store state. Report it another way (log or a separate status) or ignore it. Real defect.

2. src/ui/settings.rs (draw, `DragValue` retention) — `changed()` fires every frame while dragging, so each step sends `SettingsAction::HistoryRetention` and writes SQLite on the UI thread, then `reload_ai_providers` runs (src/ui/app/ai.rs:226+) and reloads providers needlessly. Low impact; save on `drag_stopped`/`lost_focus`. Taste, not a blocker.

3. src/ui/settings.rs, `Settings.history_retention_days` — the field holds a second copy of a stored setting and the UI never re-reads it after a failed store write, so UI and store can disagree. Minor.

4. src/store/history.rs:`prune_history` — starred entries are exempt; the card says only "older than retention are pruned". Defensible and tested, but an undeclared rule: the retention label ("Keep history for N days") does not say that 0 = all, nor that stars stay. Optional: say so in the UI label/hover.

5. .kanban/architecture.md interfaces — `AiProvider` and `SettingsAction` gain public items (`share_server`, `share_error`, `HistoryRetention`, `Settings.history_retention_days`, `Store::{history_retention_days,set_history_retention_days,prune_history}`, `DEFAULT_RETENTION_DAYS`) beyond the fixed signatures. Required by the card, so acceptable; the architecture doc should be updated by the overseer.

## Checked, no issue
- Masking happens at reply shaping (kv/reply.rs) for array and RESP3 map replies, so export/copy see `***`; matches `requirepass`, `masterauth`, `*password*` case-insensitively; Nil values stay Nil. Live test added (ignored).
- Provider flags default false for new providers; migration 6 keeps old behaviour for existing providers (`= local`). Context builder drops server name and error text when not shared; test covers the default non-local prompt.
- Prune runs once on start; threading rules untouched (no new threads/channels). No extra traits/generics.





### test-coverage
# A-09 review — test-coverage, round 1

Acceptance criteria 1–3 each have a test (live masking, non-local prompt, pruning). Gaps are in the wiring and edge cases around them.

## Findings

1. src/store/ai.rs:175 (tests) — no test saves and reloads a provider with `share_server`/`share_error` set to true; every fixture uses false/false. Swapped `row.get(6)`/`row.get(7)`, a dropped column in UPDATE or INSERT, or a lost flag all pass. Add a round-trip with `share_server=true, share_error=false` (and the reverse), for insert and update.
2. src/store/db.rs:142-144 — the migration backfill `UPDATE ai_providers SET share_server = local, share_error = local` has no test. The older-store upgrade tests insert no provider rows. If the UPDATE is dropped, upgraded local providers silently stop getting server name and error text. Add an upgrade test: a v5 store with one local and one non-local provider, then migrate and assert the flags.
3. src/ui/app/tests/ai.rs:481 — only the default (both flags false) is tested end to end. `share_server: provider.share_server` / `share_error: provider.share_error` in src/ui/app/ai.rs:203 can be swapped, or hard-coded, and still pass. There is no opt-in test: a non-local provider with exactly one flag true must carry only that item. Use a provider with `share_server=true, share_error=false`, then the reverse.
4. src/ui/app/ai.rs:148-151 (`plan_context`) — the plan prompt takes the provider's `share_server` and hard-codes `share_error: false`, with no test. Dropping the provider check in `plan_context` leaks the server name to a non-local provider through "explain plan" and nothing fails. Add a test that the plan prompt of a non-local provider has no server name by default, and none of the error text even when `share_error` is true.
5. src/ui/settings.rs:394 (`commit`) — `commit` copies `share_server`/`share_error` from the form, but the settings tests only use false/false. A `commit` that drops them (`share_*: false`) passes. Add a test that sets the flags in the form and asserts the saved `AiProvider`.
6. src/kv/reply.rs:541 — no negative test that the mask applies to `CONFIG GET` only. `is_config_get` could be removed and the test still passes, which would hide values in `HGETALL` of a hash that has a field named `password`. Add a test: `HGETALL` with a field `requirepass`/`password` keeps its value. Also add a `CONFIG GET` pair whose value is Nil, which stays NULL and is not masked.
7. src/store/history.rs:171 — the retention test uses 91d/89d, so the boundary is not exercised: `<` vs `<=` at exactly 90 days. It also covers `history_retention_days` only for the default, set, and 0; the read-back of an unparsable stored value falling back to 90 is untested. Cheap to add an exactly-90-days entry and a garbage `app_settings` row.
8. src/ui/app.rs:324-327 and src/ui/app.rs:417-421 — pruning on start (`App::new`) and loading `history_retention_days` into `Settings` are untested. `App::new` needs a `CreationContext`, but the prune call and the settings load can move into `App::start`, or a small helper that takes a `Store`. As it stands, removing the prune call keeps all tests green, so "pruning on start" is only proven at the store method level. Likewise `SettingsAction::HistoryRetention` handling (src/ui/app/ai.rs:226) has no test that the value reaches the store.

## Not findings
- src/ui/settings.rs DragValue drawing is exempt as `show*`.
- The live test (tests/live_redis.rs:546) asserts `***` on a read-only profile, as the criterion says. It is `#[ignore]`, so it was not run here.




