# Review brief Y-35 — facet: code-guidelines

You review ONE facet of card Y-35. You do not fix anything; you do not commit.

## The card
## Story

As a CE developer, I want to read the last N messages of a topic, or from a time on, and grep their payload, with the payload readable beside the list, so that I see what passed through a topic for an agreement.

## Scope

- Messages sub-tab: `Latest N` / `From <time>` / `Earliest N` (N default 50, max 1 000), `Grep` on the payload, Stop
- list `publish time | key | size` (+ message id weak); the selected message's payload in the value pane (Y-40) with its properties (`X-Pulsar-*` headers as `k=v`) under it
- walks on the worker thread, streamed into the list, cancel flag between calls

## Out of scope

- producing, acking, skipping, subscriptions
- schema-aware decoding (Y-47): raw payload as text/JSON/hex via `value_view`

## Acceptance criteria

- [ ] live: after the test publishes 5 JSON messages (test-side ureq), `Latest 3` shows the last three newest first; selecting one shows its JSON as a tree; `Grep agreement-42` keeps only the matching one
- [ ] live: `From <time>` resolves the start via `messageid/{ts}` and walks forward
- [ ] test: one `examinemessage` (or ledger entry) GET per message, stop honoured between calls, never the peek endpoint
- [ ] a payload over 1 MiB is cut with a note; binary shows as hex (from `value_view`)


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
