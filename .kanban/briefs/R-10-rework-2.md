# R-10 — engine::Kind with caps and the read-only classifier

You implement card R-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Move `Kind` to a neutral `engine` module and give it the methods the app asks engines about.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- The interface is fixed in the section `Engines, Elasticsearch, test suites` of `.kanban/architecture.md` (`engine/mod.rs`); implement `Mssql` and `Redis` only, `ALL: [Kind; 2]`.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/engine/mod.rs`, `src/lib.rs`, `src/store/profiles.rs`, `src/ui/run_gate.rs`, `src/ui/profiles.rs`, callers
of `decide`/`decide_kv` in `src/ui/app/**`.

## Acceptance criteria
- [ ] `engine::Kind { Mssql, Redis }` with `ALL`, `label`, `parse`, `display`, `caps`, `default_port`, `check_read_only` as in the architecture (Elastic comes in R-18); `store::profiles::Kind` is a re-export, every existing use compiles unchanged
- [ ] `caps()`: Mssql all true; Redis all false (table tested)
- [ ] `check_read_only`: Mssql = `sql::readonly::check_read_only`; Redis = every non-empty line parsed with `kv::command::parse_line` and checked with `kv::readonly::check_read_only`, a parse error counts as a write
- [ ] `run_gate::decide(kind, script, read_only, override_on, confirm_writes)`; `decide_kv` is gone; the existing `decide`/`decide_kv` tests pass on the new signature
- [ ] the profile form's port default uses `Kind::default_port` (no `Kind::` match left in `ui/profiles.rs` for ports)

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
# R-10 review — test-coverage (round 1)

Ran `cargo test -q`: 898 lib tests pass.

Findings:

- src/engine/mod.rs:96 (`check_kv_script`, blank-line skip) — no test. `parse_line("")` yields no args and `kv::readonly::check_read_only(&[])` returns `Err("empty command")`. Dropping the `is_empty()` skip would make `"GET a\n\nGET b"`, a trailing newline or an indented blank line count as writes and prompt a confirm on every read-only script. No test has a blank line, so this regression passes the suite. AC 3 says "every non-empty line". Add `Kind::Redis.check_read_only("GET a\n\n  \nGET b\n")` → Ok.
- src/engine/mod.rs:79 (`Kind::check_read_only`) — the AC 3 contract has no direct test on the method. The only coverage is indirect through `decide` in `run_gate`. Missing in `engine::tests`:
  - Mssql delegates to the SQL classifier (`SELECT 1` Ok, `DELETE FROM t` Err).
  - Redis all-read multi-line script → Ok.
  - Redis write on a later line → Err with that command's reason.
  - Empty script on both kinds.
  A swapped match arm or a first-line-only loop would pass the suite as it stands, because the `decide` tests only cover single or two-line scripts with the write on line 2 (`kv_override_asks_with_the_redis_reason`).
- src/ui/app/run.rs:171 (`App::kind`, default fallback) and the call in the explain/actual-plan path at :203 — the kind is now taken from the link. No test shows that `gate_for` or the plan path routes a Redis profile to the Redis classifier. The old `is_kv()` branch had the same gap. Replacing `self.kind(profile_id)` with `Kind::default()` would be undetected. This is the real behaviour change of the card. If `App` is hard to build in a test, extract the pure `kind` lookup, or accept as a known gap.

Not findings:

- The caps table test is a full table for both kinds (AC 2 ok).
- Label round-trip and `default_port` tests are fine. The store tests pin the literal `"mssql"` label, so the label stays stable.
- The `decide`/`decide_kv` tests were all ported to the new signature, with the Redis cases on `Kind::Redis` (AC 4 ok).
- The port-switch tests in `ui/profiles.rs` still cover `Kind::default_port` (AC 5 ok).



