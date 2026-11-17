# Review brief Y-55 — facet: test-coverage

You review ONE facet of card Y-55. You do not fix anything; you do not commit.

## The card
## Story

As a long-time user, I want the local store to stay small, so that recent objects and saved index views do not grow forever.

## Scope

- `recent_objects`: at most 500 rows per server; a touch past that deletes the oldest `last_used` rows of that server in the same transaction
- `index_views`: rows untouched for 180 days are pruned at startup next to `prune_history`

## Out of scope

- history (already bounded)

## Acceptance criteria

- [ ] store test: 600 touches on one server leave 500 rows, the newest; another server's rows are untouched
- [ ] store test: a view older than 180 days is gone after startup pruning, a fresh one stays
- [ ] a pruning failure is logged and does not stop startup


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

# Y-55 review — test-coverage (r1)

Tests run: `cargo test -q` passes.

## Findings

1. src/store/recents.rs:241-288 — the "another server untouched" check cannot fail. The other server's rows are seeded AFTER the 600 touches, so no prune ever runs while they exist. Dropping `server_name = ?` from the DELETE or its subquery still passes. Seed the other server first, with a `last_used` older than every touch, then touch.
2. src/store/recents.rs:241-288 — `last_used` ordering is not exercised. All 600 touches share about the same `now_ms()`, so survivors are decided by the `rowid DESC` tiebreak. `ORDER BY rowid DESC` alone, or `last_used ASC`, may also pass. Seed rows with explicit, out-of-rowid-order `last_used` values near the cap (an old row inserted last must be evicted) and assert which ones survive.
3. src/store/recents.rs — no test that re-touching an existing object at the cap evicts nothing and bumps its recency. This is the upsert path, where the row count does not grow. A bug that prunes on every touch, or ignores `ON CONFLICT`, goes unseen. Also untested: a touch on a server under the cap deletes nothing.
4. src/store/views.rs:217-265 — there is no test at the exact cutoff (`updated_at == now - 180d`, kept by `<`). The 181 and 179 day cases leave `<` vs `<=` unpinned. This is minor.
5. src/ui/app/tests/housekeeping.rs:49-52 — `app.store.is_some()` catches nothing: `prune_store` returns a `Vec` and cannot abort startup. The `eprintln!` loop in `App::new` (app.rs:503) is not asserted: the criterion "logged" rests on the returned strings only. The reverse case, a history failure still pruning views, is also untested. The two-element array is built eagerly, so this is low risk.

## Criteria map

- 600 touches leave 500, the newest: covered. Other-server isolation: weak (finding 1).
- View older than 180 days gone, fresh one stays: covered.
- Prune failure logged, startup continues: partly covered (`prune_store` reports the failure and continues; the log call is not asserted).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
