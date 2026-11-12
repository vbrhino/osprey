# Review brief F-18 — facet: test-coverage

You review ONE facet of card F-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want keywords, strings and comments coloured, so that scripts are readable.

## Scope

- SQL via the existing lexer, redis-cli lines, console request lines + JSON bodies; only visible lines laid out; colours from `ui::theme`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [ ] a multi-line comment colours correctly when its start is off-screen (tested)
- [ ] matching bracket highlighted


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

# F-18 review — test-coverage (r1)

Ran `cargo test -q` (green) and `cargo run --release --example perf_frames` (`editor_scroll_50k` median 0.2 ms, ok).

## Findings

1. src/ui/editor.rs `a_comment_opened_far_above_colours_the_lines_it_covers` — the AC says "start is off-screen"; the test never scrolls. It shows 300 lines unscrolled and reads colours from the whole-text galley, so it only proves that `sql_spans` handles a long block comment. That is still the right behaviour to pin, but unclosed `/* …` (runs to the end), nested `/* /* */ */` and `*/` followed by code are not covered. A regression in `block_comment_end` nesting or the unclosed case would pass. Add direct `sql_spans` tests for these. Also a second case with the comment end far below the start.

2. src/ui/editor.rs `matching_bracket` — only one forward case is tested (`(` at caret 0 with a `)` inside a string). Untested:
   - a closer before the caret, searching backward (`checked_sub` path)
   - the bracket before the caret winning over the one after it
   - nesting depth, `(a(b)c)`
   - mixed kinds `[` `{`
   - a bracket in a comment or a `[ident]`
   - `BRACKET_REACH` giving up
   - a bracket at the end of the buffer (`at < bytes.len()` guard)

   A flipped direction, a depth bug or a wrong tie-break would pass. This is a pure helper and should be tested directly with `(text, caret) -> Option<(usize, usize)>`.

3. src/ui/editor.rs layouter cache (`LaidOut`) — no test covers invalidation. Nothing checks that colours follow an edit, an engine switch (`set_engine` after a first frame) or a width change, or that `paint_bracket_match` skips when `laid_out.text != galley.text()`. A stale `laid_out` after typing or an engine change would show wrong colours and pass every current test, because each test builds a fresh `Editor` and shows it once. Add a test that shows text, changes the text or engine, shows again, and asserts the new colours.

4. src/ui/editor.rs `sql_spans` / `redis_spans` / `console_spans` / `json_spans` edge cases are untested, and the helpers are pure so they are cheap to test:
   - SQL: `--` line comment, `''` doubled quote, `N'…'`, `@var`, `"ident"`, unclosed string, non-ASCII identifiers (the byte-slicing paths)
   - redis: escaped quote `\"`, unclosed quote, `-1` / `1.5` as numbers, blank lines
   - console: multi-line `"""` literal (the `literal` state across lines), `//` comment, lowercase method, `GETX` not a method, a `-` / digit run in JSON, an unclosed `"""`

   The `"""` state machine and the escape handling are the likeliest places for a regression.

5. examples/perf_frames.rs `editor_scroll` — the warm-up `frame(false)` is outside the timings, so the cold highlight and layout of 50 000 lines is never measured. Re-layout after an edit is not measured either (`editor_type_5k` covers only 5 000 chars). The AC says "scrolls at 60 fps", so the median is the right metric, but the 0.2 ms figure is a pure cache hit. Not a defect against the AC as written. Noting it because "only visible lines laid out" (card scope) is not exercised by any test: the layouter lays out the full text, and no test asserts otherwise.

6. src/ui/theme.rs `Tone`, `tone_color`, `bracket_fill` — no test that tones map to distinct colours. A palette edit that makes `Comment == Plain` would silently defeat every `color_of` assertion in the editor tests, since they compare against `tone_color(..)` and not literals. One test asserting that all `tone_color` values are pairwise distinct would close this.

7. src/ui/editor.rs `the_matching_bracket_is_highlighted` — the `wash[1].0 - wash[0].0 > 6.0 * width` threshold is a magic distance. It does show that the string bracket is skipped, but a partner at the wrong place within that range would pass. Assert the partner's x against `pos_from_cursor` of the expected char instead.

## Verdict

Findings 2 and 3 are real gaps against the "matching bracket highlighted" criterion and the cached layout. Finding 1 is a partial gap against the "off-screen comment" criterion: the behaviour is tested, the edge cases are not.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
