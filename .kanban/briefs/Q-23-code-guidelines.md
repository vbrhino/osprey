# Review brief Q-23 — facet: code-guidelines

You review ONE facet of card Q-23. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Redis profiles next to my SQL Server profiles, browsing keys and running commands in tabs, so that one tool covers both.

## Scope

- `src/ui/link.rs`: `Backend::Kv(KvHandle)`, `Link.keys`
- `src/ui/app/**`: connect, run, cancel and tree for Redis links
- `src/ui/conn_tree.rs`: key tree under an open Redis profile

## Out of scope

- AI, Explain, completion, palette for Redis (shown disabled with a tooltip)

## Acceptance criteria

- [ ] connecting a Redis profile spawns `kv::worker` (injected spawner in tests) and sends `KvCommand::Connect(KvConfig::from_conn(..))`; a bad database index shows the error in the tree
- [ ] Run in a tab bound to a Redis profile sends `KvCommand::Execute` through the same run gate (the classifier for `decide` is `kv::readonly` on each line: a refused line on a read-only profile opens the override dialog; confirm-before-write as for SQL) — tested
- [ ] the tree shows the key tree under an open Redis profile; `Open(key)` → `tabs.open_key(p, key)` with `view_command(key, type)` and runs it
- [ ] Explain, the AI request buttons, completion and Ctrl+P are disabled for Redis tabs
- [ ] history records Redis commands under the Redis `DbKey`
- [ ] a live check by the overseer: connect to 127.0.0.1:16379, browse, open a hash key, run `GET` and refuse `SET` on a read-only profile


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
