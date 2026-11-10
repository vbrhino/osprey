# N-07 review — test-coverage (r1)

Scope judged: `git diff build...HEAD` (protocol.rs, worker.rs, session.rs). No tests added or changed.

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green.

## Per acceptance criterion
- `Command`/`Event` match `architecture.md` — compared by hand against `.kanban/architecture.md:226-244`: same variants, same fields, same types. The compiler enforces the shape and the exhaustive matches in worker/session; a runtime test would add nothing.
- `cargo test -q` stays green with the placeholder arms — verified green.

## Findings (non-blocking)
- src/db/worker.rs:132 — no test that `Explore` answers `ExploreFailed` with the same `request_id` and `node` (and `UseDatabase` answers `UseFailed` with the same `database`). The existing `execute_without_a_connection_answers_its_own_query` pattern runs without a server. Why it matters: an arm that sends nothing, or the wrong id, leaves an explorer node stuck in "loading". Low value now, since N-08/N-09 replace these arms; the echo-the-id contract should be tested in those cards.
- src/ui/session.rs:101 — no test that `ContextChanged`/`Explored`/`ExploreFailed`/`UseFailed` leave `Session` unchanged (architecture.md:350). Why it matters: it would catch e.g. `ExploreFailed` being folded into the `QueryFailed` arm and failing the running query. N-15 changes `ContextChanged` handling, so a test here would be short-lived; fine to defer to N-15.

Neither is a defect in this card's scope (the card asks only for compiling placeholder arms).

VERDICT: accept
KANBAN-DONE N-07
