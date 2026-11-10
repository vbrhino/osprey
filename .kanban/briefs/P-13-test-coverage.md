# Review brief P-13 — facet: test-coverage

You review ONE facet of card P-13. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to read a long, JSON or XML value in full and pretty-printed, so that NVARCHAR(MAX) and XML columns are usable.

## Scope

- `src/ui/cell_view.rs`: `Pretty`, `prettify`, `show_cell`, tests

## Out of scope

- editing values

## Acceptance criteria

- [ ] a JSON object or array (after trimming) prettifies with 2-space indent; invalid JSON falls back to `Text`
- [ ] XML starting with `<` prettifies with 2-space indent per element depth, text and attributes kept, via `roxmltree`; invalid XML falls back to `Text`
- [ ] plain text returns unchanged as `Text`
- [ ] `show_cell`: column name, `JSON`/`XML`/`Text` label, a read-only scrollable monospace view, a `Copy` button; NULL shows `NULL` in weak text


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

# P-13 review — test-coverage, round 1

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test cell_view`: 13 passed.

## Findings

- `src/ui/cell_view.rs:139-146` — text inside an element that also has child elements (mixed content, e.g. `<a>note<b/></a>`) is not covered: deleting the whole `else if child.is_text()` branch keeps all 13 tests green. The AC says "text … kept", and with that branch gone this text is silently dropped from the view and the copy. Add e.g. `prettify("<a>note<b/>tail</a>") == (Xml, "<a>\n  note\n  <b />\n  tail\n</a>")`.
- `src/ui/cell_view.rs:64-70` / `:336-345` — only the `XML` label is asserted. `Pretty::Json => "XML"` or `Pretty::Text => "JSON"` would pass every test, but the AC requires `JSON`/`XML`/`Text` labels. Assert the label for a JSON value and a plain-text value as well, e.g. by turning `a_pretty_cell_is_labelled_and_drawn_monospace` into a loop over the three kinds.
- `src/ui/cell_view.rs:32` — XML detection after trimming is untested (the JSON side has `json_is_found_after_the_padding`). Changing `trimmed.starts_with('<')` / `pretty_xml(trimmed)` to use `text` does not break anything today because roxmltree rejects leading whitespace. With `text`, a padded XML column falls back to `Text`, and no test catches it. Add a case like `prettify("\n  <a/>\n").0 == Pretty::Xml`.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
