# Review brief F-27 — facet: test-coverage

You review ONE facet of card F-27. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want to see where a search spends time, so that I can make it faster.

## Scope

- `Profile` toggle on a `_search` request adds `"profile": true` and shows a tree per shard with time and percent

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a bool query with two clauses shows both with times (fixture)
- [ ] the toggle does not alter the editor text
- [ ] a response without a profile section shows a message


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

# F-27 review — test-coverage, round 1

Ran `cargo test -q profile`: 95 passed. All three acceptance criteria have a test; findings are edge gaps and one weak test.

## Findings

- src/es/reply.rs:608 (`a_profiled_search_adds_the_profile_set_after_the_hits`) — the only `shape` test uses a body without a profile section, so it asserts just the *message* fallback. No test that `shape` appends the real tree (columns `shard`/`query`/..., rows after the hits). If `shape` pushed `message_set()` always, or the wiring dropped the real set, tests stay green. Also asserts `len()==2` twice by building the same shape twice (redundant). Fix: feed `bool_profile()`-like body through `shape` and assert `sets[1]` has the `time_ms` column and 3 rows.
- src/ui/app/tests/es.rs:390 — test name/comment claim "only an Elasticsearch connection offers the toggle" and that the toggle is gated on `Kind::Elastic` in `run.rs`, but nothing tests the negative: no test that a SQL/non-Elastic connection shows no "Profile" checkbox, and none that `profile_search = true` on a non-Elastic connection sends the script unchanged. Removing the `Kind::Elastic` guard in `run.rs:346` (would corrupt a SQL script through `with_profile`'s fallback or, worse, profile a non-ES run) or `elastic` in `view.rs` passes all tests.
- src/ui/app/tests/es.rs:390 — no test that toggle *off* sends the text unchanged (the default path). If `run` always called `with_profile`, only this test (which sets it on) runs; the baseline would break unseen. Add toggle-off assertion: `requests[0].body` is `None`.
- src/es/profile.rs:216 — `with_profile` fallback "script that does not parse stays as it is" (documented in the doc comment) is untested. A regression returning `String::new()` or a partial rewrite on parse error would lose the user's text sent.
- src/es/profile.rs:216 — `with_profile` multi-request ordering of a non-search followed by a search is covered, but a request with a *pre-existing* `"profile": false` (overwritten to true) is not; `insert` overwrite is the behaviour and unpinned. Minor.
- src/es/profile.rs (`profile_set`) — untested branches that carry the "percent" acceptance: (a) `total == 0` → `0.0` (division guard; a regression gives `NaN`/`inf` text); (b) several root nodes in one shard or several `searches` entries (percent is of the sum of roots; only one root is tested); (c) depth ≥ 2 indentation (`"  ".repeat(depth)`; only depth 1 asserted); (d) missing `time_in_nanos`/`type`/`description`/`id` defaults. One extra fixture with a grandchild, two roots and a zero-time shard covers a–c.
- src/es/profile.rs:242 `percent_is_per_shard` — would still pass if `total` were summed per `searches` entry instead of per shard, and both shards use a single root of 100%, so it does not distinguish "per shard" from "per root". Weak: use two roots in one shard (e.g. 1:3 → 25/75) alongside a second shard.
- src/es/profile.rs `asks_profile` — only exercised indirectly; no case for `"profile": false`, `"profile": "true"` (string) or a non-search path with `profile:true`. A regression to `body.get("profile").is_some()` stays green; user then gets an unwanted extra "message" set for every search whose body mentions `profile` falsy.

## VERDICT: rework
(Real gaps: `shape` never tested with a real profile; the Kind-gate and toggle-off paths of the UI wiring are unpinned; `percent_is_per_shard` does not catch the bug it names.)


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
