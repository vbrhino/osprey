# Review brief F-05 — facet: test-coverage

You review ONE facet of card F-05. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want shards, unassigned reasons and index settings as tables, so that a yellow cluster explains itself.

## Scope

- `diagnostics/elasticsearch/{shards,allocation-explain,indices,nodes}.es`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] shards: `GET /_cat/shards?format=json` with state; allocation explain (`GET /_cluster/allocation/explain`, a 400 "no unassigned shards" becomes a one-row message); indices with settings (shards, replicas, refresh) and stats; nodes with heap and disk
- [ ] all pass the gate; live test on 19200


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

# F-05 review: test-coverage (r1)

Findings:

- src/es/reply.rs:27, 601 — The 400 matcher and its only test rest on an invented body. The fixture is "There are no unassigned shards in this cluster." and the matcher is `contains("no unassigned shards")`. From memory, real Elasticsearch answers "unable to find any unassigned shards to explain [...]". I could not check this live: 19200 returned 401 without credentials. If the real text differs, a healthy cluster still shows an error. Nothing would fail, because the fixture was written to fit the matcher. Fix: pin the fixture to a body captured from the live cluster, or match on a stable field (status 400 plus the `illegal_argument_exception` type and the route) as well as the text.
- tests/live_es.rs:362-382 — The live test never reaches the 400 path. `TestIndex` creates the index with default settings (1 replica). On a single-node scratch cluster that leaves an unassigned replica, so explain returns 200 with a real explanation. The row-count check passes either way. No test shows that the worker turns the 400 into the one-row message, so the acceptance criterion "400 becomes a one-row message" is covered only by the unit test of the pure helper. Fix: add a live case with `number_of_replicas: 0` on every index, or assert the message column and text when the cluster is green.
- src/es/worker.rs:260 — The new branch in `execute` has no non-live test. If the call were dropped or the arguments swapped (`answer.body` against `req.path`), only an `#[ignore]` live test could notice, and it cannot see the 400 case (previous finding). Nothing runs it in `cargo test`.
- src/es/reply.rs:601-606 — The helper test omits edge cases the code handles: a path with a query string (`?x=1`), a trailing slash (`/_cluster/allocation/explain/`), and a different 400 body on the same route (the "stays an error" comment promises this, but the test only varies the body to `{}`). A bug in the `split('?')` / `trim_end_matches` logic would go undetected. The cell text is also never asserted, only the row count and column name.
- src/diag/mod.rs:230-232 — The loader test checks titles only. It does not check engine, kind, or that each bundled `.es` file parses into the requests the card names (`/_cat/shards`, `/_cluster/allocation/explain`, `/_cat/indices` plus `_settings`, `/_cat/nodes`). Editing a script path, the `h=` columns or the `format=json` would pass. The criteria name state, settings (shards, replicas, refresh) and heap/disk, and nothing asserts those columns are requested. The live test checks only `total_rows > 0` per script.
- tests/live_es.rs:362-382 — `total_rows > 0` is weak for `indices.es`, which runs two requests. If the second (`_settings`) returned nothing, the script would still pass. The test also does not check that the shards result has a `state` column, that nodes has heap and disk, or that settings has refresh_interval, number_of_shards and number_of_replicas. That is the content the card asks for.
- tests/live_es.rs:362-382 — The test mixes two concerns in one case (read-only passthrough and explain message). With the loop over all diagnostics, a failure points at a title but not at which assertion mattered. It also skips the "live test on 19200" intent for the 400 case, as noted above.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
