# Review brief Y-35 — facet: architecture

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

# Y-35 review — architecture, round 1

Checked: `git diff build...HEAD` (13 files). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (1905 unit tests pass).

Threading and scope hold. The walk runs on the Pulsar worker thread. Answers stream back as `Event::PulsarMessage` over `std::sync::mpsc`. The cancel flag is read between requests in `stopped()`. The UI only emits `TopicAction`. `Cargo.toml` and `lib.rs` are untouched. `chrono` is already a dependency. Only the Pulsar, event, session and tab plumbing the card needs changed.

## Findings

1. src/pulsar/worker.rs:~560-640 (`walk_back`, `walk_front`, `walk_from`) — the walks use the raw `count` from the `Ask` variant, not `ask.count()`.
   - `Ask::count()` clamps to 1..=1000 and `messages::file` truncates with it, but the worker never calls it.
   - Today only the UI builds an `Ask`, and the UI clamps, so nothing breaks yet.
   - The clamp lives in the module the card owns, so the worker should call it. A walk would otherwise run 5 000 requests while the list keeps 1 000.
   - Fix: `let count = ask.count()` in `walk`, and pass it down.

2. src/pulsar/worker.rs `read_messages` — a partitioned topic walks up to 64 parts, each with its own `count` requests, so it makes up to 64 × `count` requests (64 000 at N=1000).
   - `file` then truncates to N.
   - This is the correct way to merge parts, but the cost is unbounded by the card's N cap.
   - Not a defect against the acceptance criteria. Name it in the doc comment, or park it as a decision.

3. .kanban/architecture.md:229-230, 1214, 1599 — the file layout and the signature block are not updated for `pulsar/messages.rs`.
   - The layout line still reads `pulsar/mod.rs pub mod console; protocol; …`, with no `messages`.
   - The `PulsarCommand` enum lacks `Messages`.
   - `Event::PulsarMessage` and `TopicTab`'s new fields are missing.
   - The brief says the card implements the signatures architecture.md lists, but they are not listed.
   - This is a doc gap. It is outside the code diff, but the next card reads from it.

4. src/pulsar/messages.rs `matches` — it lowercases the whole payload (up to 1 MiB) for every message on every frame the grep is applied.
   - Check how `topic_view` calls it: if `show_messages` filters per frame with `kept: &[usize]` rebuilt each frame, that is O(list × payload) per frame at up to 1 000 messages.
   - This violates the UI-never-blocks and per-frame-cost rules in architecture.md "Performance rules".
   - Cache the kept indices on grep or list change, or use a case-insensitive byte search without allocating.

## Not findings (checked)
- `Ask`, `Position`, `Message` and the request builders are small and used. No trait or generic is added without need.
- The `Answer` change from `String` to `Vec<u8>` is needed for binary payloads, and `text()` and `failure()` are used.
- The peek endpoint is never built, and a test asserts every path passes `readonly::check`.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
