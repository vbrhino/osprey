# Review brief P-29 — facet: test-coverage

You review ONE facet of card P-29. You do not fix anything; you do not commit.

## The card
## Story

As any user of this open-source tool, I want to configure my own AI commands, mark which are local and pick a default, so that the AI works with whatever setup I have.

## Scope

- `src/ui/settings.rs`: `Settings`, `SettingsAction`, `split_command`, tests

## Out of scope

- HTTP providers (later)

## Acceptance criteria

- [ ] `split_command` splits on whitespace, honours `'…'` and `"…"` and backslash escapes; unclosed quote → `Err`; empty → `Err`
- [ ] the window lists providers (name, command, `local`, default ★); a form with name, one `Command` line, `Local model` checkbox, `Default` checkbox; Save → `Save`, Delete (with confirm) → `Delete`
- [ ] examples shown under the command field: `claude -p`, `qwen`, `ollama run qwen3`; a note: the prompt contains schema, SQL and (when you include them) result rows, so run AI CLIs without tool or file permissions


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

# P-29 review — test-coverage, round 1

fmt, clippy, tests: green (378 passed).

## Findings

1. src/ui/settings.rs (`the_form_shows_the_examples_and_the_warning`) — `EXAMPLES[0]` ("claude -p") is also the `hint_text` of the empty Command field, drawn as a text shape. The assertion passes even if the "Examples:" row is removed or loses `claude -p`. Only `qwen` and `ollama run qwen3` are really guarded. Fix: give the command a value before reading the texts, or count occurrences, so the hint no longer matches.

2. src/ui/settings.rs (`split_command` tests) — no test for the trailing-backslash `Err` ("A command may not end in a backslash."). That is an unclosed-escape branch of the criterion (backslash escapes); dropping it silently swallows the backslash.

3. src/ui/settings.rs (`split_command` tests) — no test for the truly empty string `""` (only `"   "`). Criterion says "empty → Err"; a regression to e.g. `line.is_empty()` check ordering would pass. Add `split_command("")`.

4. src/ui/settings.rs (`split_command` tests) — no test for `started` semantics: an empty quoted argument (`claude -p ""` → `["-p", ""]`) and adjacent quote/bare concatenation (`a"b c"d` → one word). Replacing `started = true` on quotes with a non-empty-word check would pass all current tests but drop empty args.

5. src/ui/settings.rs (`an_argument_with_a_space_survives_the_form_round_trip`) — only a space is round-tripped. The `quoted` branches for `"`, `'` and `\` are untested; dropping the `\\` escaping in `quoted` would corrupt such args on the next Save with no failing test. Add args like `say "hi"`, `C:\x`, `it's`.

6. src/ui/settings.rs — Cancel is untested: it must close the form and emit no action (neither Save nor Delete). Also untested: Delete is disabled while the open form is a New (id `None`), and the Delete confirmation does not fire when the form was never saved.

7. src/ui/settings.rs (`a_frame_without_a_press_asks_for_nothing`) — weak: catches only an every-frame action. Largely redundant with the `None` asserts in other tests. Low value; keep or drop.

8. src/ui/settings.rs — Local/Default checkboxes are never clicked; tests set `form.provider.local` directly. Criterion "a form with … checkboxes" and the Save carrying their state are covered only by field assignment. A checkbox bound to the wrong field would pass. Exercise via `press(…, "Local model")` / `"Default"` then Save.

## Verdict

Criteria 1 and 2 are mostly covered; criterion 3 note/example is partly vacuous (finding 1). Gaps are in edge cases, not core behaviour.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
