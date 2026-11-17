# Review brief Y-35 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-35 review r1 — test-coverage

`cargo test -q` passes. Findings:

1. src/pulsar/messages.rs:61 (`Position::at_or_after`) and test at messages.rs:~470 — the helper is called nowhere outside its own test (`walk_from` uses `at.ledger >= end.ledger` instead). The test pins dead code and catches no bug in the walk; the real end-of-topic logic has no direct test. Delete both, or use the helper in `walk_from`.
2. src/pulsar/worker.rs:544 (`walk_front`) — the "same id twice means the end" break has no test. Every Earliest test has a broker with enough distinct messages. Removing the break makes Earliest(N) on a short topic list the last message N times. Add a worker test: Earliest(5), the broker answers 247:0, 247:1, 247:1 → 2 messages, QueryDone 2. The live short-topic test only covers Latest.
3. src/pulsar/worker.rs:575 (`walk_from`) — termination at the topic end has no test. The 3-message test ends because the fake broker has no 4th answer, and the next-ledger test ends on `count`. The `at.ledger >= end.ledger` break and the `next.ledger > at.ledger` guard, the only guards against an endless forward walk, are untested. Add a case: a refused entry in the last ledger ends the walk with QueryDone, not a loop or a failure. Add a case: `messageid` naming the same or an earlier ledger ends the walk.
4. AC "binary shows as hex" — no test sends a non-UTF-8 payload through `show_payload` / the Messages page (`topic_view.rs` tests, live page test). `value_view` tests prove the hex shape, but not that the pane feeds the raw `Vec<u8>`. A switch to `String::from_utf8_lossy` in the pane would pass every test. Add a topic_view test: payload `[0xff,0x00,…]` → the pane draws the "hex" label.
5. AC "payload over 1 MiB is cut with a note" — `message()` cut (messages.rs) and the note (topic_view.rs `a_payload_cut_short…`) are tested separately. No test shows that a body over `BODY_LIMIT`/1 MiB, as read by the worker, reaches the page as a cut payload with the true size. Check what `request()` does with a body above BODY_LIMIT. If it truncates before `message()`, `size` is the truncated length and the note never shows for a real message. Cover this with a worker test using a >1 MiB body.
6. src/pulsar/messages.rs `file()` — tests cover distinct publish times only. Messages published in one millisecond (batched produce, as the live test does) hit the `>=` / `<=` tie branches; no test pins their order. Also no test files messages from two parts of a partitioned topic into one window with `count` truncation (merge order across parts). Add a tie case and a two-part interleave case.
7. src/ui/app/tests/pulsar.rs — Stop is not tested at app level. `topic_view` tests the Stop action and the worker tests the cancel flag. Nothing shows `TopicAction::Stop` reaching `uplink.cancel`, or that a stopped read leaves the tab usable (running state cleared, messages kept). Add one app test: Read, send a message, Stop, `QueryFailed(cancelled)` → the message stays and the tab is idle.
8. tests/live_pulsar.rs `a_walk_from_a_time…` — AC "From resolves via messageid/{ts}" is live-covered only against a single ledger. The ledger hop is mock-only. Acceptable, but the mock (worker.rs:1785) invents the broker's `messageid` answer for `published+1`; nothing live checks that shape. Low priority.
9. src/ui/app/tests/pulsar.rs:~655 — the grep assertion mixes two behaviours (streaming, grep) in one test. The final `Earliest(3)` "starts over" assertion checks `messages.is_empty()` but not that `selected` and the previous grep/ask are reset. A stale `selected` index after a refill is the plausible bug (index out of range or the wrong row). Assert `selected` after the restart.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
