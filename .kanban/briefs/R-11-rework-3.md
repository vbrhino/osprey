# R-11 — Ask caps, not is_kv

You implement card R-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Replace the 14 `is_kv()`/`tab_is_kv()` checks (they really ask "is this SQL Server?") with capability
questions.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- Find them: `grep -rn "is_kv\|tab_is_kv" src`.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/ui/link.rs`, `src/ui/app.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] `grep -rn 'is_kv' src` is empty; `Link::kind()` and an app helper `tab_caps() -> Caps` (the active tab's link kind, Mssql caps when no link) exist
- [ ] each former branch asks the matching cap (explain, ai, completion, palette, databases, catalog, table_tabs) or, where it sends an engine-specific command, matches on `Backend` in `ui/link.rs`
- [ ] behaviour unchanged: all existing tests pass by name and count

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


## Rework round 3: fix these review findings (your code is on this branch)

### architecture
# R-11 review — architecture (r2)

No commit since r1 (HEAD fc32bc3, worktree clean); the diff is unchanged. Both r1 defects remain:

- src/ui/conn_tree.rs:188 — still `if !link.kind().caps().catalog` to pick KeyTree vs Explorer. Unfixed: a cap stands in for an engine-specific UI choice; Elasticsearch would get the KeyTree.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — still `Kind::Redis => kv, _ => sql`. Unfixed: wildcard sends SQL commands for any other engine; no compiler help for a third engine.

The r1 no-action notes stand.




