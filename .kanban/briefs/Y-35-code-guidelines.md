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

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-35 review r1 — code-guidelines

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, no `#[allow]`, no non-test `unwrap()`, every new item has a `///`. I did not run `cargo test`.

## Findings

1. `src/pulsar/messages.rs:263-269` and `src/ui/topic_view.rs:325-331` — `matches` allocates twice per message: `String::from_utf8_lossy(..).to_lowercase()` of the whole payload, plus `grep.to_lowercase()`. `show_messages` runs it over every message on every frame while the grep is non-empty (hover and scroll repaint too). Worst case is 1 000 messages × up to 1 MiB lowercased per frame. This is the hot-path allocation the facet names. Fix: a case-insensitive search that does not allocate, or filter once when the grep or the list changes and keep the `kept` indices.
2. `src/pulsar/worker.rs:825`, `848`, `883` — `walk_back`, `walk_front` and `walk_from` loop on the raw `count`. `Ask::count()` (clamp 1..=`MAX_MESSAGES`) is used only by `messages::file`. A `PulsarCommand::Messages` with `Latest(0)` walks nothing, while the list window is clamped to 1. A count over the cap walks every request and then drops the extras. Use `ask.count()` in `walk` and pass it down. The ceiling then has one owner, not the DragValue plus `file`.
3. `src/pulsar/messages.rs:90-91` — two match arms with identical bodies. Merge into `Ask::Latest(count) | Ask::Earliest(count) | Ask::From { count, .. } => count.clamp(1, MAX_MESSAGES)`.
4. `src/pulsar/messages.rs:236` — `body.iter().take(MAX_PAYLOAD_BYTES).copied().collect()` goes byte by byte. Use `body[..body.len().min(MAX_PAYLOAD_BYTES)].to_vec()`.
5. `src/pulsar/worker.rs:858` — `last = Some(message.id.clone())` clones the id on every step. Compare against `last` before `ship` moves the message, or keep the last position as a `Position` via `header_position`.
6. `src/pulsar/worker.rs:764-768` — `failure` allocates the `reason` with `str::to_owned` only to format it. Borrow it: parse into `Value`, then `if let Some(reason) = body["reason"].as_str()`.
7. `src/pulsar/worker.rs:903-905` — `body(..).ok()` drops the broker's error on the ledger hop, so a refused or failed hop ends the walk silently as a short list. Surface the error when it is not an end-of-topic answer.
8. `src/ui/topic_view.rs:429-437` — `show_row` clones `key` and `id` into `String`s each frame for each visible row, just to build a `RichText`. Build the `RichText` from the borrowed `&str` instead; only `publish_text` and `bytes` need to allocate.
9. `src/ui/topic_view.rs:353-359` — `let mut count = tab.count; … tab.count = count;` is a needless copy. Pass `&mut tab.count` to `DragValue` directly.
10. `src/ui/topic_view.rs:480-482`, `src/ui/tabs.rs:166-170` — the `%Y-%m-%d %H:%M:%S` literal appears twice more although `MOMENT` is defined. `publish_text` and `an_hour_ago` should use one shared const.
11. `src/ui/topic_view.rs:457` — `value_view::cached(ui, (0, index, 0), ..)` keys the cache by list index. Streaming inserts shift indices, and a new read reuses index 0. `Entry::holds` compares only length and 64-byte edges, so two same-length payloads that differ only in the middle can show the previous payload. Low odds, but the pane is wrong when it happens. Key by something stable, such as the message's position in the broker, or hash the id into the cell.
12. `src/ui/app/view.rs:1198-1203` — `match … { Some(topic) => topic_view::show(..), None => Vec::new() }` reads better as `.map_or_default(..)` or `let Some(..) else`. Taste.

## Notes

- Findings 5-12 are minor. Findings 1 and 2 are the ones I would not leave.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
