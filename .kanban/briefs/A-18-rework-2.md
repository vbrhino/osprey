# A-18 — Binary-safe Redis

You implement card A-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: `GET "\xff\xfe"` → "argument is not valid UTF-8"; `# c⏎PING` is refused as a write; SCAN is read as `Vec<String>` (`src/kv/worker.rs:331,244`, `src/kv/command.rs:156`).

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
`src/kv/*`, `src/ui/key_tree.rs`, `tests/live_redis.rs`.

## Acceptance criteria
- [ ] live: a binary key does not fail the tree scan and shows escaped
- [ ] `GET "\xff\xfe"` works
- [ ] `# comment` + `PING` runs PING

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
# A-18 review — architecture, round 1

Checked: `git diff build...HEAD`, `.kanban/architecture.md`. `cargo fmt --check`, clippy `-D warnings`, `cargo test -q` pass. Live tests not run.

## Findings

1. src/kv/reply.rs:44 (`view_command`) with src/kv/worker.rs:593 — **defect** — the tree now hands out the *escaped* key name (`escape_bytes`), and `view_command` runs it through `quote_arg`, which escapes again. A tree key `\xff\xfe` (or any key holding `"` or `\`) becomes `GET "\\xff\\xfe"`, which Redis reads as the literal text `\xff\xfe`. Clicking a binary key in the tree opens another key or nothing. The AC says the tree shows binary keys escaped and typed `\xHH` works, but the tree→tab path is never covered. The live test types the escape by hand and bypasses `view_command`. Before the card, key names were raw, so keys with `"` or `\` have regressed too. Fix: `view_command` must wrap the escaped name in quotes without escaping again (e.g. a `quote_escaped` taking `escape_bytes` output; bare when safe), and a unit test `view_command(&escape_bytes(&[0xff,0xfe]), "string")` must parse back to those bytes. Keys opened from outside the tree (plain text) must still go through `quote_arg`. The two callers need to be told apart or the key kept as bytes.

2. .kanban/architecture.md:932 — signature drift — `parse_line` now returns `Vec<Vec<u8>>`, not `Vec<String>`. This is needed for the AC (a non-UTF-8 argument must be allowed), but the architecture contract is not updated, and the new public `escape_bytes`, `words` and crate-visible `unescape` are not listed. `check_read_only(&[String])` and `shape(&[String], ..)` are unchanged, so no other module changed. Record the new signatures in `architecture.md` (overseer), or state that this is accepted.

3. src/kv/worker.rs:459 — minor — `words` is built for every command, and `words[0]` then indexes it. This is safe because empty args `continue` earlier. Variable `words` shadows the imported fn `words`. Rename it (`texts`) for readability. Not a defect.

## Scope / threading
- Only `kv/command.rs`, `kv/reply.rs`, `kv/worker.rs`, `engine/mod.rs` and `tests/live_redis.rs` change, with no `Cargo.toml`, `lib.rs` or `mod.rs` edits. Fine.
- No threading changes. The scan still runs on the DB thread, with the cancel flag checked as before.
- No over-engineering: `words` is a small adapter that avoids rewriting `readonly`/`reply`. `unescape` is reused for the scan prefix, which is needed for subfolder scans of binary keys.
- Comment skipping: `is_comment` was already there. The new `check_kv_script` change just makes the gate see words. OK.





### test-coverage
# A-18 review — test-coverage (r1)

Unit tests pass (14 + others); live tests are `#[ignore]` and were not run.

- src/engine/mod.rs:168 `check_kv_script` — changed to `words(&args)` and skips `is_comment` lines, but no test covers it. Criterion 3 (`# comment` + `PING`) is only tested in the live worker test, which goes through `worker::execute`, not the engine gate. A regression there (comment line parsed as command `#`, refused on a read-only profile before it reaches the worker) is caught by nothing offline. Add a unit test: `check_kv_script("# c\nPING")` is Ok, `"# c\nSET a b"` is refused, and a script with `GET "\xff"` is Ok (the lossy-words path).
- src/kv/command.rs:28 `is_comment` — no unit test (leading whitespace `  # x`, `#` alone, `PING # not a comment` false). Pure helper; cheap to cover.
- src/kv/worker.rs:705 `glob_escape` — now byte-based, signature changed, still no unit test. Only the live test `a_prefix_holding_a_glob_character...` covers it. Add: `*?[]\` escaped, non-UTF-8 byte `0xff` passes through unchanged. This is the piece that makes a binary folder prefix match.
- src/kv/worker.rs:660 `usage_of` — now escapes the key, but the test passes only ASCII `b"a"`. A binary key (`&[0xff]`) → `key == "\\xff"` is not asserted; the analyse path (Criterion 1, "does not fail the tree scan") has no binary coverage, live or unit. Add one assertion.
- tests/live_redis.rs:946 — binary-key live test only covers a key whose escape is unambiguous. Missing the literal-backslash case (key text `a\xff` typed as bytes vs. the key `a` + 0xff) — covered offline by the round trip, so low severity.
- src/kv/command.rs `escaped_bytes_round_trip_through_unescape` — good, but the non-UTF-8 fallback branch of `unescape` (`_ => name.as_bytes()`, e.g. a prefix with a lone `"` or unterminated escape) is untested. A prefix like `a"b` must stand for itself; breaking that silently lists the wrong folder.



