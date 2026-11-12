# A-13 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` — all clean. No `#[allow]` added.

Findings:
- src/ui/app/view.rs:767-768 — `show_messages` follows the closing `}` of the previous fn with no blank line — every other fn in the file has one; rustfmt does not flag it, but it breaks the file's layout.
- src/ui/app/events.rs:288-293 — `TabMessage::Error(message.clone())` is allocated on every QueryFailed, even when the dedupe finds it already filed; also `contains` then `push` moves the clone. Minor (cold path); could compare against the last `Error` entry by `&str` and clone only on push.

No dead code, no match-vs-if-let issues, new `Event`/`ResultsTab` variants are covered exhaustively.

VERDICT: accept

KANBAN-DONE A-13
