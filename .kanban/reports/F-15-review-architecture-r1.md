# F-15 review — architecture, round 1

Checked: `git diff build...HEAD` (one commit, c41c3e4). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.
Threading holds: the DB thread collects `Info` messages and sends one `Event::Messages` over the existing mpsc uplink; the UI only parses and draws. No `Cargo.toml`, `lib.rs` or other-module change beyond the new `sql::statistics` and `ui::app::messages` modules and their `mod` lines.

## Findings

- src/ui/app/messages.rs:11-18, src/ui/app/run.rs:390-398, src/db/worker.rs:1033-1060 — `STATISTICS OFF` is a text suffix on the script, so it runs only if every batch succeeds. A failed or cancelled batch `break`s out of the batch loop and the suffix is never sent. The session keeps `STATISTICS IO, TIME ON`, so the next run with the toggle off still gets statistics messages. That breaks "toggle off sends no SET" in effect and leaks session state. The worker already has the right mechanism: the plan request is turned on before the batches and turned off after them, also after a failure (`Plans::request()` on/off at worker.rs ~1010-1075). Put the statistics `ON`/`OFF` there, driven by a flag on the `Execute` path, instead of splicing `GO`-separated SQL in the UI. Why it matters: the DB thread owns session state, and the UI should not emulate it with string concatenation.
- src/ui/app/run.rs:390-398 — `with_statistics` is an `if/else if` chain with the Elastic `with_profile` branch. It works only because the two kinds are mutually exclusive. It also replaces `sql` after `session_set.apply(&sql)` and `record`, so history and the `SET` tracker see the unwrapped text. This is fine today, but the three-way choice on kind is easy to break. It disappears if the first finding is fixed in the worker.
- src/db/worker.rs:1166-1176, 1180-1182 — `Collected` is introduced to carry `xml`, `messages` and `bytes`. The `bytes` field and the `MESSAGES_LIMIT` (1 MiB) cap are not in the card. They are small and defensible, but `Collected` and the cap add a new abstraction for a card that only needs a `Vec<String>`. Optional: drop the cap, or keep it and name it in the card.
- src/ui/app/view.rs:243-245, src/db/worker.rs:1103-1114 — every query now returns `Event::Messages` and a Messages tab for any `PRINT` or info message, with the toggle off. The card names only the IO/Time summary. Raw-message availability is an acceptance criterion, so this is acceptable. Note it as scope growth, not a defect.

## Not findings

- `ResultsTab::Messages` and the `set_of`/`slot_index` arms are consistent with the existing `Plan`/`Details` arms.
- `parse_statistics`, `StatsSummary` and `TableIo` are plain structs and free functions, with no trait or generic. `.kanban/architecture.md` lists no signatures for this card, so none can be violated.
- The gate test change (tests/gate.rs:123-127) is needed because the editor bar now draws for MSSQL without a connection.

VERDICT: rework

KANBAN-DONE F-15
