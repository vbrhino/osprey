# P-01 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (5172799; 7451186 only moves the card).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green (247 + 2 passed, ignored live tests).

Findings: none.

- `Cargo.toml`: exactly the three pinned lines of the brief, appended to `[dependencies]`; lockfile adds only their transitive deps.
- Every new file has one `//!` line and no code: no `#[allow(..)]`, no `unwrap`/`expect`, no dead items, no extra public items.
- `mod` declarations match the module tree in `architecture.md` (sorted alphabetically, consistent with existing files).
- The new crates are not used yet; that is by design (later cards) and triggers no lint.

VERDICT: accept
KANBAN-DONE P-01
