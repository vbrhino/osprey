# Review brief N-03 — facet: code-guidelines

You review ONE facet of card N-03. You do not fix anything; you do not commit.

## The card
## Story

As a user with client credentials, I want a connection to carry its read-only flag and never print its password, so that the gate knows what to enforce and no panic or log leaks a secret.

## Scope

- `src/conn/config.rs`: `read_only` field, hand-written `Debug`, `DbKey`, tests
- every struct literal of `ConnConfig` elsewhere gains `read_only: false` (compile fix only)

## Out of scope

- using `read_only` anywhere (N-08 does)
- `to_tiberius` and `display_name` behaviour

## Acceptance criteria

- [ ] `format!("{:?}", cfg)` never contains the password; a non-empty password prints as `"***"`, an empty one as `""`
- [ ] `Debug` still shows every other field, including `read_only`
- [ ] `DbKey` exists exactly as in `architecture.md`
- [ ] `to_tiberius` and `display_name` are unchanged (existing tests stay green)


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
