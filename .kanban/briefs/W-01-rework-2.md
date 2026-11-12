# W-01 — Driver patch: re-apply script and upstream proposal

You implement card W-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/W-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Keep the vendored driver patch maintainable and upstreamable (architecture: Libraries, `SQL Server driver patch`).

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`scripts/tiberius-patch.sh`, the proposal file outside the repo.

## Acceptance criteria
- [ ] `scripts/tiberius-patch.sh diff` prints a diff of 5 files (+87/−17 today)
- [ ] `apply` on a fresh copy of the registry 0.13.0 source reproduces `vendor/tiberius` exactly (report the check)
- [ ] the proposal text exists and names the three changes and their tests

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
# W-01 review — test-coverage (r1)

Checked: `scripts/tiberius-patch.sh diff` -> 5 files, +87/-17 (matches AC1). `apply` on a fresh copy of registry 0.13.0 -> clean, `diff -r -x .cargo-ok -x Cargo.lock` vs vendor/tiberius: IDENTICAL (AC2). Proposal exists, names the three changes and their tests; the test names it cites exist in tests/live.rs (AC3).

Findings:

1. scripts/tiberius-patch.sh:43 — `apply` on an already-patched tree is not guarded: `patch` prints "Reversed (or previously applied) patch detected! Assume -R? [y]", defaults to yes non-interactively, REVERSES the patch on all 5 files, then the script prints "applied cleanly" and exits 0. Reproduced (second `apply` on the identical tree). Silent un-patching with a success message; no `--forward`/dry-run check. Real defect in an edge case of the `apply` criterion (it must "report conflicts").
2. scripts/tiberius-patch.sh — no test or self-check at all. Nothing fails if `diff` stops being 5 files/+87/-17, if `apply` stops reproducing vendor/tiberius, or if the pristine lookup breaks (e.g. CARGO_HOME glob, exit 2 path). AC2 was verified by hand only. A small script mode (e.g. `check`: apply onto a copy of pristine and `diff -r` against vendor) or a shell test would make the criterion repeatable.
3. Conflict path untested — the `*.rej` / exit 1 branch was never exercised (no fixture of a drifted tree). The "reports conflicts" half of the scope is unverified.




