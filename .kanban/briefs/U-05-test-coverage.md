# Review brief U-05 — facet: test-coverage

You review ONE facet of card U-05. You do not fix anything; you do not commit.

## The card
## Story

As a user with a huge script open, I want typing to stay instant, so that a big file does not make the editor sluggish.

## Scope

- `src/ui/editor.rs` / highlighting: on a keystroke, re-lex and lay out only what changed or what is visible; reuse the cached galley/rows for the rest

## Out of scope

- other editor features

## Acceptance criteria

- [ ] `editor_type_50k` in `examples/perf_frames.rs` p95 ≤ 16 ms (today 79 ms)
- [ ] `editor_type_5k` and `editor_scroll_50k` stay within budget
- [ ] highlighting stays correct after an edit that opens or closes a block comment (test)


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

# U-05 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Only one test added (`typing_a_block_comment_open_or_closed_recolours_the_lines_below`); `cargo test -q` passes.

Findings:

- src/ui/editor.rs:1173 (`sql_respan`) — no equivalence test against `sql_spans`. The incremental lexer is new, has shift/sync/straddle logic, and the only guard is one scenario (typing `/*` then `*/` as a single chunk, 300 identical lines). Bugs it would miss: wrong `delta` shift after a newline insert/delete, a multi-line string literal (`'...\n...'`) opened/closed by a quote, `--` line comment edits, edit at byte 0 / at end of text, deleting (not inserting) text, multi-byte chars (`é`) before the edit. Add a table/property test: for a set of (old, new) pairs, `sql_respan(new, sql_spans(old), Edit::between(old, new)).0 == sql_spans(new)`.
- src/ui/editor.rs:~791 (`Edit::between`) — no unit test. Front/back overlap (`room` cap), char-boundary back-off of `start` (multi-byte char changed), identical texts, pure insert, pure delete, repeated chars (`aaa` -> `aaaa`) are all untested; an off-by-one gives a wrong `new_end`/`delta` that silently corrupts spans or paragraph reuse. Pure helper, so not exempt.
- src/ui/editor.rs:824 (`lay_out` paragraph reuse) — nothing asserts the reuse the card is about: that untouched paragraphs keep their `Arc` galley (`Arc::ptr_eq`) and that only the touched line(s) are laid out again. A regression to a full re-layout passes every test (the only guard is the perf example, which is not a test). Also untested: reused paragraphs after a line insert/delete (the `old_next` / `start - delta` matching), wrapped lines (finite `wrap_width`), trailing `\n`, empty text (`paragraphs.is_empty()` branch), non-Mssql kind (full re-highlight path), wrap_width change with same text.
- src/ui/editor.rs:2745 — the new test types `/*` and `*/` as one chunk each; a single `/` then `*` keystroke (the real typing case, and the `straddled` check where an old run reaches into the edit) is not exercised. It also only checks colours of `foo` and `2`, not the lines above the edit or that the galley text still equals the buffer. Add one-char-at-a-time typing and a check that lines above stay unchanged.
- src/ui/editor.rs:2705 (`color_of`) — rewritten to read glyph mesh colours with manual `chars` accounting against `ends_with_newline`; no test of the helper itself, and the concat galley's single plain section means the old section-based lookup can no longer be used, so a wrong index silently returns `None`/wrong colour. Existing tests that call it pass, which gives some coverage, but a wrapped-line or multi-byte case is untested.
- AC1/AC2 (`editor_type_50k` p95 ≤ 16 ms, `editor_type_5k`, `editor_scroll_50k`) — only in `examples/perf_frames.rs`, not a test; acceptable as the card defines the budget there, but no test guards the concatenated galley's equivalence to a direct layout (cursor placement, row count, galley size) which the perf win depends on (`Galley::concat` with a single dummy section).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
