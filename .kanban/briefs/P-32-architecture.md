# Review brief P-32 — facet: architecture

You review ONE facet of card P-32. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Script definition / F12 on a table to return its CREATE TABLE, so that I can read its DDL.

## Scope

- `src/db/catalog.rs` `definition_query`: the primary-key `OUTER APPLY` selects `i.name` next to `STRING_AGG` without `GROUP BY i.name`; the server rejects every definition request with error 8120.

## Out of scope

- any other change to the definition or catalog queries

## Acceptance criteria

- [ ] live `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for` passes
- [ ] live `an_object_that_is_not_there_fails_the_definition_it_was_asked_for` passes
- [ ] the full live suite on 127.0.0.1:14330 is green


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-32 review — architecture (r1)

Diff: `git diff build...HEAD` — `src/db/catalog.rs`, `src/ai/runner.rs`.

- src/ai/runner.rs:630-642 — idle-timeout test retimed (300 ms→1 s, sleeps 0.15→0.4 s) in a module the card never names; unrelated to definitions. Scope says nothing else changes. Belongs in its own card.
- src/db/catalog.rs:207,225-228 — `OBJECT_DEFINITION(OBJECT_ID(@P1))` replaced by an `OUTER APPLY` on `sys.sql_modules`, a second change to the definition query. Card scope: only the missing `GROUP BY i.name`; "any other change to the definition or catalog queries" is out of scope. Not needed to fix error 8120. If the live acceptance tests really required it, the card must be re-scoped or the change split out and justified; as delivered it is undeclared scope growth. It also adds one more `{db}`-qualified reference (test count 7→8).
- .kanban/architecture.md:299 — public doc comment of `definition_query` still says `OBJECT_DEFINITION`; stale if the sql_modules change stays. Signature itself is unchanged (OK).
- `GROUP BY i.name` fix itself (catalog.rs:224) is minimal and correct; signature, threading and module boundaries untouched; no new abstractions.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
