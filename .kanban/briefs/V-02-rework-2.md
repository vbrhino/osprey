# V-02 — Row limit: setting and the paused bar

You implement card V-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/V-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The UI of the section `Row limit` of `.kanban/architecture.md`.

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`src/ui/app/**`, `src/ui/settings.rs`, `src/store/settings.rs`, `src/ui/link.rs`.

## Acceptance criteria
- [ ] test with a fake handle: `Paused` shows the bar with the formatted count; Load more raises the allowance by the limit; Stop raises cancel and the status reads `stopped at N rows`
- [ ] limit 0 starts with no allowance (unlimited); the setting survives a restart (store test)
- [ ] the export dialog notes `exports the N loaded rows` while paused (test)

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

### code-guidelines
# V-02 review — code-guidelines (round 1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all pass. No `#[allow]` added.

## Findings

1. `src/ui/app/paused.rs.bak:1` — stray backup committed (`git ls-files` tracks it). It is a stale copy of `paused.rs` that differs only at line 166 (`fetch_update` vs `try_update`), so it is dead code and misleading. Remove it from the branch.
2. `src/ui/app/paused.rs:129-156` — five `bool` flags (`more, all, stop, yes, no`) resolved by an `if / else if` chain. Prefer one `Option<BarAction>` enum set in the closure and a `match` on it. Brief asks for `match` over if-chains; also removes the impossible-state flags.
3. `src/ui/app/paused.rs:84` — `paused_rows(&mut self)` needs only `&self` (`pause_of`, `tabs.running` read). Needless `&mut` blocks borrowing from callers (e.g. `export.rs:103` has to call it before the menu closure).
4. `src/ui/app/paused.rs:57-59` and `74-80` — the "pause belongs to the current running query" check is written twice. Extract one helper.
5. `src/ui/app.rs:265,514` — `std::collections::BTreeMap` spelled inline twice; import it with the other `use` lines.
6. `src/ui/app/run.rs:381` — no blank line between `start_query`'s closing brace and the doc comment of `start_allowance` (neighbouring items are separated). Cosmetic; rustfmt does not enforce it.
7. `src/ui/app/paused.rs:41-51` — `format_count` allocates two `String`s per frame while the bar/menu is open. Not a hot path; low priority (could write straight into the label).

## Verdict
Finding 1 is a real defect (dead tracked file); the rest are small.



