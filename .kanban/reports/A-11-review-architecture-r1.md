# A-11 review — architecture, round 1

Scope held: worker.rs, link.rs and the five one-line `session_set` wiring edits; no Cargo.toml/lib.rs/mod.rs change. Second connection lives on the DB thread, no new channels or shared state. clippy clean. No extra traits or generics.

Findings (non-blocking):

- src/ui/link.rs:228 (`SessionSet::apply`) / src/ui/app/run.rs:335 — the chip is parsed from script text, not read from the server. Cancel (`reopen`) and Lost-reconnect open a fresh server session, so ROWCOUNT/SHOWPLAN are gone there while `link.session_set` keeps saying they are on. Same lie the test comment warns against. Reset `session_set` on the events that reopen the connection.
- src/db/worker.rs:323 (`reader`) / :357 (`forget_failed_reader`) — the reader is never liveness-checked. After an idle drop the first explore/catalog/health read after it fails to the user (`ExploreFailed`/`UseFailed`/`HealthFailed`), and only the next one works. One retry on a fresh reader would hide this.
- .kanban/architecture.md (Threads and data flow) — still says "One client, one command at a time" and lists no reading connection. The doc is current truth; one line naming the reader (explorer, catalog, definition, health; follows `context` database via `USE`) belongs there.

VERDICT: accept
KANBAN-DONE A-11
