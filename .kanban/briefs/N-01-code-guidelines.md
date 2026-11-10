# Review brief N-01 — facet: code-guidelines

You review ONE facet of card N-01. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the new dependencies pinned and every new module file present, so that later cards only fill in one file each and never touch Cargo.toml or mod declarations.

## Scope

- `Cargo.toml`: add the three dependencies exactly as in the brief
- `src/lib.rs`: `pub mod store;`
- `src/sql/mod.rs`, `src/db/mod.rs`, `src/ui/mod.rs`, new `src/store/mod.rs`: declarations as in `architecture.md`
- new empty files (one `//!` line each): `sql/lex.rs`, `sql/readonly.rs`, `db/catalog.rs`, `store/db.rs`, `store/profiles.rs`, `store/secrets.rs`, `store/history.rs`, `store/favorites.rs`, `ui/profiles.rs`, `ui/explorer.rs`, `ui/history.rs`

## Out of scope

- any logic
- any change to existing module files beyond the `mod` lines

## Acceptance criteria

- [ ] `cargo build` succeeds on macOS; `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `cargo test -q` are green
- [ ] `Cargo.toml` `[dependencies]` gains exactly the three lines of the brief, nothing else changes
- [ ] every file in the module tree of `architecture.md` exists and is declared


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
