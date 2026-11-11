# Q-23 — App: Redis connections

You implement card Q-23 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-23-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire Redis profiles into the app as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md` (section Redis).

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- `run_gate::decide` takes SQL; add a sibling `pub fn decide_kv(script: &str, read_only, override_on, confirm_writes) -> Gate`
  in `src/ui/run_gate.rs` that classifies each line with `kv::command::parse_line` + `kv::readonly::check_read_only`
  (an unparsable line counts as a write). Tested like `decide`.

## Boundaries
`src/ui/link.rs`, `src/ui/app/**`, `src/ui/conn_tree.rs`, `src/ui/run_gate.rs`.

## Acceptance criteria
- [ ] connecting a Redis profile spawns `kv::worker` (injected spawner in tests) and sends `KvCommand::Connect(KvConfig::from_conn(..))`; a bad database index shows the error in the tree
- [ ] Run in a tab bound to a Redis profile sends `KvCommand::Execute` through the same run gate (the classifier for `decide` is `kv::readonly` on each line: a refused line on a read-only profile opens the override dialog; confirm-before-write as for SQL) — tested
- [ ] the tree shows the key tree under an open Redis profile; `Open(key)` → `tabs.open_key(p, key)` with `view_command(key, type)` and runs it
- [ ] Explain, the AI request buttons, completion and Ctrl+P are disabled for Redis tabs
- [ ] history records Redis commands under the Redis `DbKey`
- [ ] a live check by the overseer: connect to 127.0.0.1:16379, browse, open a hash key, run `GET` and refuse `SET` on a read-only profile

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

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "Q-23: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash.


## Rework round 3: fix these review findings (your code is on this branch)

### architecture
# Q-23 review — architecture (r2)

Re-review of r1 findings against `60bcb50..24f9ddf`. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (850 passed).

## r1 findings

| # | Finding | State |
|---|---|---|
| 1 | `decide_kv` duplicated `decide` | Fixed: `run_gate.rs` has one private `decide_with(script, classify, …)`; `decide`/`decide_kv` are one-line callers; `reason` shared. No new defect. |
| 2 | Ctrl+P not gated, vacuous test | Fixed: `show_search` returns early on `tab_is_kv()` (`app.rs:748`); test now runs two frames and a SQL counter-test proves the hint is drawn there. |
| 3 | `key_kinds` second owner, not cleared on close | **Not fixed.** Still a parallel map in `App` (`app.rs:161`, filled at `app.rs:579`); `close_link` (`connection.rs:195`) still does not clear it — only `Connected` does (`app.rs:488`). |
| 4 | `TreeAction::Kv` / `failed` param vs fixed interface | Overseer action (architecture.md update); nothing for the implementer. |
| 5 | Explain refused twice | Fixed: interception in `panels.rs` removed; `run.rs:186` remains. |
| 6 | Misrouted commands dropped silently | Fixed: `misrouted()` `debug_assert!`s on the wrong arm (`connection.rs:466`); `request_catalog` now skips Kv links so the assert is not tripped by normal flow. |

## Findings

- `src/ui/app/connection.rs:195` (`close_link`) — `self.key_kinds.remove(&profile_id)` missing, as asked in r1 #3. — Stale kinds of a closed connection survive until the next `Connected`. And `src/ui/app/tests/redis.rs:369-371` states "the kinds are cleared when a connection closes", which the code does not do, so the test comment documents behaviour that does not exist. Fix: one line in `close_link` next to `self.databases.remove(&profile_id)`, or correct the comment.




