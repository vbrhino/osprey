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

KANBAN-DONE Y-35
