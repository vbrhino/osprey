# Review brief Q-22 — facet: test-coverage

You review ONE facet of card Q-22. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a Redis server's keys as a tree split on `:`, loaded lazily, so that I find keys in a big cache.

## Scope

- new `src/ui/key_tree.rs`, `src/ui/mod.rs`

## Out of scope

- the app (Q-23)

## Acceptance criteria

- [ ] `children(keys, "user:")` of `user:1`, `user:2:cart`, `user:2:prefs`, `order:9` → Key `1`, Folder `2` (prefix `user:2:`, count 2); folders first, then keys, each sorted
- [ ] `request(prefix)` returns `Scan` once per prefix until answered or failed (pending tracking like `Explorer::request`, tested); `apply` stores only an awaited answer
- [ ] `show`: the root lists `children(keys, "")`; a folder expands without a new scan when its prefix lies inside an already complete scan, else it scans its prefix; a key shows its type in weak text; a click on a key returns `Open(key)`; an incomplete scan shows `more keys exist — narrow the prefix`
- [ ] a filter box scans `<text>` as prefix on Enter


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

# Q-22 review — test-coverage (r1)

fmt, clippy, `cargo test` all green (829 passed).

Findings:

1. src/ui/key_tree.rs:~430 (`children_groups_on_the_colon_with_folders_first`) — the input is already in sorted order for both folders (2, 3) and keys (1, 9), so the test passes if the BTreeMap sort is replaced by first-seen order. AC "each sorted" is not tested. Fix: put the input out of order (`user:9` before `user:1`, `user:3:a` before `user:2:cart`).
2. src/ui/key_tree.rs:~430 — `children(keys, "")` (the root listing, used by `show`) is never tested directly; the prefix `""` and a key equal to the prefix itself (`user:` under `user:`, empty name) are uncovered edge cases of the pure helper.
3. src/ui/key_tree.rs:~478 (`a_prefix_is_scanned_once_until_it_is_answered`) — only the Ready path of "until answered or failed" is checked after apply; the Failed → re-request path is covered in the next test, fine. But a second `apply` of an already-answered event (duplicate/stale after Ready) is not asserted to return false; `store` only matches `Loading`, a bug accepting any state would pass.
4. src/ui/key_tree.rs:`covering` — "closest complete scan" (`max_by_key` on prefix length) and "an incomplete ancestor is skipped" are untested. Only one complete scan exists in any test, so choosing the shortest or an incomplete ancestor would pass. This is pure, testable logic (`source`/`covering`) behind the AC "expands without a new scan when inside an already complete scan, else scans".
5. src/ui/key_tree.rs:enter test — asserts only that `Scan("user:")` is sent; not that the root then lists `children(keys, "user:")` (the `self.root` assignment). A bug that scans the prefix but keeps rendering the old root passes. Also Enter on an already-scanned prefix (no second scan) and Enter with empty text are not covered.
6. src/ui/key_tree.rs:`reset` — public, no test. A bug leaving `scans`/pending ids in place (or not clearing `root`/`filter`) passes; Q-23 depends on it for new connections.
7. src/ui/key_tree.rs:`show_node` failed-retry (`header_response.changed()` + `Failed`) — no test that collapsing/expanding a failed folder re-sends the scan, nor that the failure message is shown. `changed()` on a CollapsingHeader response may never fire, in which case the retry promised by the docs is dead; the `request` half is tested, the wiring is not.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
