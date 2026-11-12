# Review brief F-28 — facet: test-coverage

You review ONE facet of card F-28. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want an index's settings, mapping, aliases and size in one view, so that I understand an index without five requests.

## Scope

- index tab → Details: settings (shards, replicas, refresh), mapping as field table (type, analyzer, index, doc_values, dotted multi-fields), aliases with filters, docs and store size

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] nested and multi-fields show with dotted paths (fixture)
- [ ] sizes human-readable
- [ ] works on a read-only profile; live test on 19200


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

# F-28 review — test-coverage (r1)

`cargo test -q` passes. Findings:

- src/es/details.rs:197 (fields test) — fixture has only `object` parents (`properties` without `type`) and `fields`. A mapping with `"type":"nested"` plus `properties` is not covered, though the criterion says "nested". Both branches of `collect_fields` run for a nested field (its own row, then its children). A bug that skips children of typed parents would pass. Add a `nested` field with children.
- src/es/details.rs:197 — no test for the multi-index (alias) case that the doc comment promises: a field listed once (`dedup_by`) and sorted. Removing sort/dedup would not fail any test.
- src/es/details.rs:~215 (settings test) — the comment says "falling back to a blank", but the code falls back to `1s (default)`. The test only covers the default path; an explicit `index.refresh_interval` (e.g. `30s`, `-1`) is never asserted. A wrong key or ignored value passes. Add an explicit-value case.
- src/es/details.rs:~205 (sizes test) — `human_size` boundaries untested: exactly 1024 (`1.0 KiB`), 1023, and the cap at PiB (`unit < UNITS.len()` loop; an off-by-one would panic on index). Also a non-numeric `store.size` → `n/a` is untested. The criterion "sizes human-readable" rests on a single value (1.5 MiB).
- src/es/worker.rs:~302 (`index_details`) — no test of the failure policy: one call fails → `n/a` figures, all four fail → `QueryFailed`. The worker tests already have a mock `TcpListener` (worker.rs:662), so it is testable. Likewise there is no test that only GETs are issued (the read-only claim rests on the live test alone).
- src/ui/app/index_details.rs:57 (`apply`) — only the happy path is tested. Missing: `QueryFailed` → `Failed`, then `retry_failed` re-asks; an event for another profile or an unknown query id passes through unchanged; `forget` on reconnect. These are real bugs in routing logic (an answer swallowed or leaked into the hits).
- src/ui/app/tests/index_tabs.rs:~480 — the happy-path test sends `ResultStarted` with empty columns and never asserts the set content or that the Details slot appears for an index tab (`view.rs` slot push, line 151). Removing that `|| tab.index.is_some()` would not fail any test.
- tests/live_es.rs:~470 — live test is `#[ignore]` and never asserts `Documents` (docs.count), aliases, or the `Primary shards` row. The "read-only" proof is only that the call succeeds. No alias is created, so the alias set and the `_alias` path are unexercised live. Acceptable but thin; add a docs-count assertion and one alias.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
