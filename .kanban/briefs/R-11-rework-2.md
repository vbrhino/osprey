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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# R-11 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings, tests green (902 passed); `grep -rn is_kv src` empty.

Findings:
- src/ui/conn_tree.rs:188 — tree choice (KeyTree vs Explorer) asks `caps().catalog`. Catalog is "lists objects for completion/search", not "which tree renders". Elasticsearch (catalog false) would render the KeyTree instead of its IndexTree. architecture.md says engine-specific UI/commands are chosen by matching the engine (Backend/Kind), not by a cap. Match on `link.kind()` (exhaustive) instead. Also outside the card's named scope (`link.rs`, `ui/app/**`) but required by the empty-grep criterion; the match is the right form.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — `Kind::Redis => kv, _ => sql` wildcard sends the SQL `Command` for every other kind (incl. `Elastic`). Defeats the stated goal that a new variant makes the compiler list each place, and the card's "a third engine never falls into the SQL Server branches". Criterion says engine-specific sends match on `Backend` in `ui/link.rs`; here the match lives in `app/` on `Kind` with a catch-all. Spell out `Kind::Mssql`/`Kind::Redis` arms (and `Kind::Elastic` arm failing the tab per architecture.md), or move the send into a `Link` method matching `Backend`.
- src/ui/app/connection.rs:100 — `App::kind` is moved and its source changed (`link.profile.kind` → `link.kind()` via backend). Equivalent today; fine. But `Link::kind()` hard-codes `Sql→Mssql`, so a second SQL-ish backend or Elastic backend needs a new `Backend` variant anyway — OK, no action; noted only so R-12/R-18 extend this match rather than add a parallel one.
- src/ui/app/connection.rs:108 — `tab_caps` falls back to the bound profile's kind when the link is closed, not "Mssql caps when no link" as the criterion literally reads. Needed to keep Redis closed-tab behaviour unchanged (old `tab_is_kv` did the same). Correct; criterion wording is looser than the code. No action.
- src/ui/app/ai.rs:26 — `NO_AI_FOR_REDIS` / `NO_PLAN_FOR_REDIS` still name Redis while the guard is now cap-based; message is wrong for a future engine. Out of scope (new behaviour); park for R-18.




