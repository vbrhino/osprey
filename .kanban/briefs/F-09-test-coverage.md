# Review brief F-09 — facet: test-coverage

You review ONE facet of card F-09. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to save a plan and open one a DBA mailed me, so that plans travel like in SSMS.

## Scope

- Save on any plan; File → Open / drop a `.sqlplan` opens the plan view without a connection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a saved file is the XML as received
- [ ] opening needs no connection; malformed XML shows a message, no panic (tested)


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

# F-09 review — test-coverage (r1)

Tests run: 1122 pass. Three new tests cover the two criteria's main paths (verbatim save, UTF-16 open + no server command, malformed/missing file → message, no tab). Gaps below.

## Findings

1. src/ui/app/plan_file.rs:195 (`decode`) — only the UTF-16 LE BOM branch is tested. UTF-16 BE (`FE FF`), UTF-8 BOM (`EF BB BF`) and invalid-bytes errors are not. A swapped endian flag or a BOM not stripped (parse fails on U+FEFF) would pass the suite. SSMS/DBA files in UTF-8+BOM are common. Add table test over the four encodings plus invalid UTF-8 / lone UTF-16 surrogate → Err (malformed criterion, "no panic").
2. src/ui/app/plan_file.rs:80-100 — the "holds no statement with a plan" branch is untested. A well-formed XML that is not a showplan (e.g. `<root/>`) or a showplan without statements must give a message and no tab. If the `is_empty` guard is dropped, an empty plan tab opens and no test fails. Also, the malformed test uses truncated XML only; add a non-XML / binary file (invalid UTF-8) case through `open_plan_file`.
3. src/ui/app/plan_file.rs:177 (`numbered`) and 143-160 (multi-document save) — pure helper and the `-2`, `-3` naming are untested. Both branches (with/without extension, index 0 unchanged) and a save of a tab with several batches (each file byte-exact) are unasserted; an off-by-one (`index` vs `index + 1`) would overwrite the first file or lose plans silently.
4. src/ui/app/plan_file.rs:166 (`is_plan_file`) / 74-82 (`open_dropped_plans`) — drop is half of the card's scope ("drop a .sqlplan") and has no test: neither the case-insensitive extension check (`.SQLPLAN`) nor that non-plan drops are ignored nor that several drops open a tab each. Pure helper `is_plan_file` is directly testable; `open_dropped_plans` can be tested by feeding `raw.dropped_files` into a `Context`.
5. src/ui/app/plan_file.rs:140-153 — failed write path (`saving the plan to … failed`) untested; save into a non-existent directory should set `plan_error` and not panic. Also `plan_error = None` after a successful save is unasserted.
6. src/ui/app/plan_file.rs:64-69,131-137 — `open_plan_dialog` / `save_plan_dialog` and the injectable `Dialog` seam have no test. The seam exists for tests but is never used: cancel (`None`) → nothing opened/written, and a chosen path → opened/saved, are unverified wiring.
7. src/ui/app/plan_file.rs:121 (`plan_is_savable`) — only the true case is asserted. Untested false cases: a tab with no plan, and a tab whose plan was replaced/cleared by a later run (documents kept in `keep` are overwritten per Event::Plan; check that a rerun with no plan does not leave a stale savable document — `keep` is only called when plans arrive, see app.rs:783). Button visibility depends entirely on this.
8. src/ui/app/tests/plan.rs (open test, ~l.612) — success test does not assert a tab was *added* (count +1) nor that an existing tab holding results/plans is left untouched; a regression that overwrites the active tab would pass. Also `app.plan_error` is not asserted `None` after a successful open following a failed one.
9. src/ui/app/tests/plan.rs (malformed test) — does not assert `app.tab` / results view unchanged, and the "missing file" half asserts only the file name in the message, not that the OS reason is included. Minor.

## Verdict

Criteria "saved file is XML as received" and "no connection / malformed shows message" each have one passing test, but decode branches, the no-plan branch, multi-document save and drop handling — all part of the stated scope — are unguarded.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
