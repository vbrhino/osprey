# Review brief Q-23 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
