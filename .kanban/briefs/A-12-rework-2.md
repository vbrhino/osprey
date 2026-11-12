# A-12 — Lossless cell text

You implement card A-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: money goes through f64 (`922337203685477.6`); varbinary is cut at 1 024 bytes plus `…` in the model; `1e300` prints 301 digits (`src/model/cell.rs:25-26,10,65-76`).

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
`src/model/cell.rs`, `src/ui/grid.rs` (display cut), tests.

## Acceptance criteria
- [ ] test: `922337203685477.5807` money renders exactly
- [ ] test: a 3 000-byte varbinary exports in full
- [ ] test: `1e300` renders as `1e300`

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

### test-coverage
# A-12 review: test-coverage (r1)

Ran `cargo test -q`: green. Diff reviewed: `git diff build...HEAD` (src/model/cell.rs only).

## Findings

1. src/model/cell.rs:~403 (`money_from_the_driver_prints_its_four_decimals`) — AC1 says "rounded to 4 decimals", but no test feeds a value with a float tail (e.g. `0.1+0.2`, `123456789.12340001`) and expects it rounded; the implementation (`write_float`) does no rounding either. Tests only use values whose shortest form is already <=4 decimals, so a missing rounding step is never caught. Add a case with a >4-decimal input and the expected rounded output (or state the criterion is met by shortest-roundtrip and test that tail-free decoded values like `x/10^4` stay clean).
2. src/model/cell.rs:~403 — scope says money "with 4 decimals"; no test pins trailing zeros (`100.0` money -> `100.0000`?). `floats_use_an_exponent_when_extreme` asserts `100.0` -> `100`, so money 100 renders `100`. Whichever is intended, the money test never exercises a whole/short money value, so the contradiction is untested. Same F64 path serves money and float; the money test is effectively a float test and would pass unchanged if money handling were removed.
3. src/model/cell.rs:~385 — float boundaries untested: switch to exponent at 1e16 (`1e15` -> `1000000000000000`, `1e16` -> `1e16`) and 1e-5 (`0.0001` is covered via money only; `0.00001` -> `1e-5` not). A wrong threshold passes every current test. Also untested: F32 extreme (`1e30f32`, F32 `0.1` shortest rather than f64 widening), negative exponents with sign (`-1e300`), `-0.0`, NaN/inf, and the `out.len() > start + 2` guard (appending to a non-empty `out` whose prior content ends in `.0` — all tests use a fresh `String`).
4. src/model/cell.rs:~366 (`binary_prints_uppercase_hex_in_full`) — covers AC2 only at `write_cell`; fine, but asserts length + prefix only, not the tail (old `ends_with("FF")` dropped). A bug that drops/corrupts bytes past 1024 with correct length would pass. Assert the last bytes (3000 % 256 = 184 -> last byte `B7`) or compare against a full expected string. Empty `Binary(Some([]))` -> `0x` also untested.
5. Scope bullet "the grid truncates for display only" has no test and no implementation visible in this diff: the old 1024-byte cut was removed from the model, nothing re-adds a display cut. If the grid should truncate, that is untested (pure helper, not exempt); if not, the scope line is unmet.
6. src/model/cell.rs:~416 (`numeric_at_money_maximum_is_exact`) — not an acceptance criterion and asserts existing `Numeric` behaviour untouched by this diff (out of scope: "anything the acceptance criteria do not name"); catches no bug introduced here.




