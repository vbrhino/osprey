# S-11 — Release and CI workflows, app metadata and icon

You implement card S-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/S-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Release automation for an easy install (section `Point-and-click search, server health, install` of `.kanban/architecture.md`, "Install and platforms").

## Constraints
- Do not push, tag or call GitHub. Files only.
- Repository placeholder: `https://github.com/OWNER/mssql-ui` (the owner fills it in).

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/` (the default); never set `CARGO_TARGET_DIR` to a shared dir.

## Boundaries
`.github/workflows/*`, `Cargo.toml` `[package]` metadata only (no dependency change), `src/main.rs`, `packaging/*`.

## Acceptance criteria
- [ ] `ci.yml`: on push and PR, matrix ubuntu-22.04 / macos-14 / windows-2022: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (Linux installs the GUI build deps: `libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev pkg-config`)
- [ ] `release.yml`: on tag `v*`, builds release for x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, aarch64-apple-darwin, x86_64-apple-darwin; packages `mssql-ui-<tag>-<target>.{tar.gz,zip}` (Linux: binary + .desktop + icon; Windows: exe; macOS: `mssql-ui.app` with Info.plist and icon) and attaches them plus `SHA256SUMS` to a GitHub release; pinned action versions
- [ ] both files pass `actionlint` if installed, else a YAML parse check (`python3 -c 'import yaml'` or `ruby -ryaml`) — report which
- [ ] the app window shows the icon (`ViewportBuilder::with_icon`), `cargo build --release` green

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
# S-11 review — architecture (r1)

Checks: `cargo build --release` green. actionlint not installed; Ruby YAML parse of both workflows OK.

Findings:
- `.github/workflows/release.yml:21-22` — `x86_64-apple-darwin` on `macos-13`; GitHub retired the macos-13 image (Dec 2025), so the job never gets a runner. With `fail-fast: true` it cancels the other targets and `release` never runs: no release at all. Fix: run it on `macos-14` (Rust cross-compiles to x86_64-apple-darwin there; `sips`/`iconutil` work the same), or at least drop the dead runner.
- `src/main.rs:10` — `if let Ok(icon)` silently swallows a decode error of an embedded constant; a broken icon would go unnoticed. Minor: `.expect("embedded icon is valid PNG")` is simpler and fails loudly. Taste, not blocking.

Not findings: no README exists, so omitting `readme` in `Cargo.toml` is right; no licence field as required; threading untouched; no extra abstractions.




