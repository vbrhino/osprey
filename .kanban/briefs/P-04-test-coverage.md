# Review brief P-04 — facet: test-coverage

You review ONE facet of card P-04. You do not fix anything; you do not commit.

## The card
## Story

As the UI, I want the commands and events for the override, plans, definitions, completion and cancel, so that the worker and the app cards can be built against them.

## Scope

- `src/db/protocol.rs`: the variants of `architecture.md`
- `src/db/worker.rs`: `WorkerHandle.cancel` (created in `spawn`), placeholder arms: `Explain` → `QueryFailed("not implemented")`, `Definition` → `DefinitionFailed("not implemented")`, `LoadCatalog` → nothing; `Execute` ignores `allow_write` for now
- `src/ui/session.rs`: the new events change nothing
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- behaviour (P-05, P-06, P-08)

## Acceptance criteria

- [ ] `Command`, `Event`, `WorkerHandle` match `architecture.md`
- [ ] `cargo test -q` and the live suite compile and stay green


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

# P-04 review — test-coverage, round 1

Scope: `git diff build...HEAD` (172b783). `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` green (260 unit; live suite compiles, 22 ignored).

AC1 (shapes match `architecture.md`) is enforced by the compiler; no test needed. AC2 green. Findings are on the scoped placeholder behaviour, which has no test.

## Findings

- `src/db/worker.rs:265` — `Command::LoadCatalog { .. } => true` is untested. `handle` returning `false` ends the DB thread; a typo or a later edit to `false` kills the worker silently and every following command goes unanswered. No test would fail. Fix: add `LoadCatalog` to the command list in `notify_fires_once_per_event` (`worker.rs:647`) before `Disconnect`; the existing asserts (2 events, `Disconnected` answered, `notify` == 2) then also prove "no event, no notify, thread stays alive".
- `src/db/worker.rs:247-263` — the `Explain` → `QueryFailed { query_id, "not implemented" }` and `Definition` → `DefinitionFailed { request_id, "not implemented" }` placeholders are untested. The UI drops answers under another id, so a wrong id (or a wrong event kind, e.g. `ExploreFailed`) leaves the request hanging forever with nothing on screen. Fix: two tests in the `execute_without_a_connection_answers_its_own_query` style that assert the id comes back in the matching failure event. They go when P-06/P-08 replace the arms; until then they pin the shape the UI cards build against.
- `src/ui/session.rs:106-114` — scope says the new events change nothing in the session; no test covers `Plan`, `Definition`, `DefinitionFailed` or `Catalog`. `Plan` carries the `query_id` of the running query, so a reducer that later treats it like `QueryDone`/`QueryFailed` would rewrite the status of the query on screen unnoticed. Fix: add the four events (with `Plan.query_id` = the running `id`) to the loop in `explorer_events_leave_the_session_unchanged` (`session.rs:562`), and widen its comment.

Not a finding: `WorkerHandle.cancel` is only created (`false`) and read by nothing yet; a test would assert trivia. Its behaviour belongs to P-05.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
