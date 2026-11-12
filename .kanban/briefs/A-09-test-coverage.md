# Review brief A-09 — facet: test-coverage

You review ONE facet of card A-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want secrets masked and my history bounded, so that the tool never shows or keeps more than it must.

## Scope

- Redis `CONFIG GET` masks values of `requirepass`, `masterauth`, `*password*` as `***`
- per AI provider: include server name and last error text yes/no (default no for non-local)
- history retention setting (days, default 90) pruning on start

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [ ] test: a non-local provider prompt carries no server name or error text by default
- [ ] test: entries older than the retention are pruned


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

# A-09 review — test-coverage, round 1

Acceptance criteria 1–3 each have a test (live masking, non-local prompt, pruning). Gaps are in the wiring and edge cases around them.

## Findings

1. src/store/ai.rs:175 (tests) — no test saves and reloads a provider with `share_server`/`share_error` set to true; every fixture uses false/false. Swapped `row.get(6)`/`row.get(7)`, a dropped column in UPDATE or INSERT, or a lost flag all pass. Add a round-trip with `share_server=true, share_error=false` (and the reverse), for insert and update.
2. src/store/db.rs:142-144 — the migration backfill `UPDATE ai_providers SET share_server = local, share_error = local` has no test. The older-store upgrade tests insert no provider rows. If the UPDATE is dropped, upgraded local providers silently stop getting server name and error text. Add an upgrade test: a v5 store with one local and one non-local provider, then migrate and assert the flags.
3. src/ui/app/tests/ai.rs:481 — only the default (both flags false) is tested end to end. `share_server: provider.share_server` / `share_error: provider.share_error` in src/ui/app/ai.rs:203 can be swapped, or hard-coded, and still pass. There is no opt-in test: a non-local provider with exactly one flag true must carry only that item. Use a provider with `share_server=true, share_error=false`, then the reverse.
4. src/ui/app/ai.rs:148-151 (`plan_context`) — the plan prompt takes the provider's `share_server` and hard-codes `share_error: false`, with no test. Dropping the provider check in `plan_context` leaks the server name to a non-local provider through "explain plan" and nothing fails. Add a test that the plan prompt of a non-local provider has no server name by default, and none of the error text even when `share_error` is true.
5. src/ui/settings.rs:394 (`commit`) — `commit` copies `share_server`/`share_error` from the form, but the settings tests only use false/false. A `commit` that drops them (`share_*: false`) passes. Add a test that sets the flags in the form and asserts the saved `AiProvider`.
6. src/kv/reply.rs:541 — no negative test that the mask applies to `CONFIG GET` only. `is_config_get` could be removed and the test still passes, which would hide values in `HGETALL` of a hash that has a field named `password`. Add a test: `HGETALL` with a field `requirepass`/`password` keeps its value. Also add a `CONFIG GET` pair whose value is Nil, which stays NULL and is not masked.
7. src/store/history.rs:171 — the retention test uses 91d/89d, so the boundary is not exercised: `<` vs `<=` at exactly 90 days. It also covers `history_retention_days` only for the default, set, and 0; the read-back of an unparsable stored value falling back to 90 is untested. Cheap to add an exactly-90-days entry and a garbage `app_settings` row.
8. src/ui/app.rs:324-327 and src/ui/app.rs:417-421 — pruning on start (`App::new`) and loading `history_retention_days` into `Settings` are untested. `App::new` needs a `CreationContext`, but the prune call and the settings load can move into `App::start`, or a small helper that takes a `Store`. As it stands, removing the prune call keeps all tests green, so "pruning on start" is only proven at the store method level. Likewise `SettingsAction::HistoryRetention` handling (src/ui/app/ai.rs:226) has no test that the value reaches the store.

## Not findings
- src/ui/settings.rs DragValue drawing is exempt as `show*`.
- The live test (tests/live_redis.rs:546) asserts `***` on a read-only profile, as the criterion says. It is `#[ignore]`, so it was not run here.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
