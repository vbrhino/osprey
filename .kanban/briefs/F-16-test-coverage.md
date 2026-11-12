# Review brief F-16 — facet: test-coverage

You review ONE facet of card F-16. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want `sel<Tab>` to expand to a template, so that common queries are two keystrokes.

## Scope

- abbreviation + Tab expands with tab stops; per-engine list; editable in settings; shown in completion

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `sel<Tab>` inserts the template with the cursor on the first stop (tested)
- [ ] a user snippet survives restart
- [ ] no expansion inside a string or comment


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

# F-16 review — test-coverage, round 1

`cargo test -q`: 1373 passed, 0 failed.

## Findings

1. src/ui/editor.rs `snippet_candidates` / popup merge — "shown in completion" (card scope) has no test. Nothing asserts that a snippet candidate appears in the popup. Nothing checks that snippets sort before catalog candidates, that an exact match comes first, or that the list is truncated to LIMIT. Break the merge and every test still passes. Add one test that types `se` with a catalog and asserts the first candidates are the snippets with detail `snippet`.
2. src/ui/editor.rs `parse_template` — no direct test. The `$0`-visited-last rule is the contract stated in the Snippet doc. The only multi-stop test uses `sel` ($1,$2,$0), and it checks stop 1 and stop 2, never `$0`. Break the `0 -> 10` mapping, the sort, or `$` followed by a non-digit and nothing fails. Add a pure unit test: `$2 a $1 b $0`, a literal `$` with no digit, and a template with no stops (the cursor goes to the end).
3. src/ui/editor.rs `follow_stops` / `set_text` — the second-stop test covers only insertion before the stop. Not covered: a deletion (the `saturating_add_signed` negative path). Not covered: `set_text` clearing stale stops, so a Tab after loading a new buffer would jump to an old offset. Not covered: a Tab past the last stop falling through to the normal Tab. Add one test for the `$0` visit and the Tab after it, and one for `set_text`.
4. src/ui/editor.rs `snippet_word` dotted guard — `t.sel<Tab>` must not expand, and it has no test. An expansion on a qualified name would rewrite a column or table reference.
5. src/ui/editor.rs `snippets_for` / engine scope — only one direction is tested: a built-in `sel` does not expand in a Redis editor. Not tested: a user snippet of engine X offered in an editor of engine Y. This is the per-engine-list criterion, and the user-snippet engine filter is its only guard. Not tested: the Redis or Elastic built-ins expanding in their own editor.
6. src/ui/settings.rs `saved_snippets` / `show_snippets` — "editable in settings" is untested. The rule that drops rows with an empty abbreviation or template is a pure helper with no test. Add a test: a half-typed row is not emitted, a complete row is.
7. src/ui/app.rs, src/ui/app/ai.rs — "survives restart" is tested at the store level only (good). Neither the load into `Settings` at startup nor the `SettingsAction::Snippets` -> `set_snippets` write path is exercised. A dropped match arm or a missing `settings.set_snippets(..)` at startup would lose snippets on restart, with the store test still green. Test whatever seam exists for the App load, or at least `Settings::set_snippets` -> `snippets()`.
8. src/store/settings.rs `snippets()` — the tolerance paths are untested: unreadable JSON, a non-array value, and an entry with a bad engine or a missing field (silently dropped). The doc comment promises this behaviour. A corrupt row must not make the editor fail to load.
9. src/ui/editor.rs `tab_does_not_expand_inside_a_string_or_comment` — the assertion `!contains("FROM")` also passes if Tab did nothing, or if the typed text is gone. Assert `editor.text == text`. `tab_expands_after_a_closed_string...` covers `''` escapes but not `]]` or `""` escapes. The case-insensitive match is covered only by the `SEL` user snippet, with the lowercase typed word.

Minor, no action: `type_and_dismiss` and `tab_expands_an_abbreviation_when_the_popup_is_closed` are good. The first test is a real regression guard for the cursor on the first stop. Criteria 1 and 3 are covered. The gaps are the "shown in completion" and "editable in settings" scope items, and the criterion 2 wiring outside the store.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
