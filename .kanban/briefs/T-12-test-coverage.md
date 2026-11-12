# Review brief T-12 — facet: test-coverage

You review ONE facet of card T-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with very large results, I want sort, export and pin to share the set, so that a 2 GiB set is never copied on the UI thread.

## Scope

- `sets: Vec<Arc<ResultSet>>`, `pinned: Vec<(String, Arc<ResultSet>)>`; `set_at` via `Arc::make_mut`; sort, export, pin use `Arc::clone`; test helpers return `Arc<ResultSet>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests
- [ ] `clone_set_1m` measures the share and reads < 0.01 ms
- [ ] rows arriving during an export leave the file at the row count it started with (tested)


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

# T-12 review — test-coverage, round 1

- src/ui/tabs.rs:1032 — `pin` test asserts only the cell value; nothing checks the pinned set is the same allocation (`Arc::ptr_eq`). Reverting `pin` (or sort/export/filter) to a deep copy keeps every test green — the card's whole point (no 2 GiB copy) has no failing test. Add `Arc::ptr_eq(&tabs.sets[1], &pinned[0].1)` in the pin test; likewise a `ptr_eq`/`strong_count` check in the export test (set shared while the export runs).
- src/ui/app/tests/export.rs:595 — rows-arriving test is racy: `write_export` spawns a thread, then the test appends. If the thread reads/finishes before `set_at` runs, the file holds the start rows even if the export read the live set, so the test passes under the bug it names. Make it deterministic: assert the export holds its own Arc before the append (e.g. `Arc::strong_count(&sets[0]) > 1` or `ptr_eq` against a pre-append clone), or block the writer until the append is done.
- src/ui/app/events.rs:459 — no test of `set_at` copy-on-write: append to a set that is also pinned/shared must leave the pinned set at its old row count while the live set grows. The export test covers this only indirectly (and racily). Add: pin, then `set_at(..).append(..)`, assert pinned `row_count()` unchanged and live grew.
- AC1 (no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests) — no guard test; relies on review. Acceptable only if the two ptr_eq checks above exist.
- examples/perf_core.rs:126 — `clone_set_1m` now clones the `Arc`; budget 0.01 ms meets AC2. Not a test; no finding beyond noting `gate_p95: false` leaves p95 ungated (median only).

`cargo test -q` run: lib/doc output shown "0 tests" in the tail only; not exhaustively verified by me.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
