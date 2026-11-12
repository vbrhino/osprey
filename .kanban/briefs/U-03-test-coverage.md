# Review brief U-03 — facet: test-coverage

You review ONE facet of card U-03. You do not fix anything; you do not commit.

## The card
## Story

As a user who needs room for results, I want to fold away the connections panel and the History/AI panel and bring them back with one click, so that the editor and grid get the full width.

## Scope

- a collapse button on each side panel; a collapsed panel leaves a slim strip with an expand button (icon + accessible name `Show connections` / `Show history and AI`) that stays visible
- shortcuts: Cmd/Ctrl+B toggles connections, Cmd/Ctrl+Alt+B toggles History/AI; state kept across restarts

## Out of scope

- other panels

## Acceptance criteria

- [ ] kittest: `Hide connections` collapses the left panel, `Show connections` brings it back at its old width; same for the right panel
- [ ] the expand strip is visible and clickable while collapsed (UAT screenshot)
- [ ] the shortcuts toggle (test); the state survives a restart (store test)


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

# U-03 review — test-coverage, round 1

Findings:

1. src/ui/app.rs:404-410 (+ tests/layout.rs, store/settings.rs tests) — "state survives a restart" is only tested at the `Store` round-trip. Nothing builds an `App` from a store that already holds a folded panel. Bugs that pass every test: `App::new` ignoring the stored state (`folded` returns false, or reads the wrong name, e.g. swapped `CONNECTIONS_PANEL`/`SIDE_PANEL`), or `set_folded` never writing. (The shortcut test does cover the write side.) The acceptance criterion needs an App-level restart test: seed the store with `panel_collapsed("connections", true)`, construct the app on it, assert `connections_folded` and that `Show connections` is rendered and `Hide connections` is not.

2. src/ui/app/tests/layout.rs:196-231 — "unfolds at its old width" never drags. The width is the default, so a fold/unfold that drops a user-dragged width and falls back to the default (`CONNECTIONS_WIDTH`/`SIDE_WIDTH` via `fit_panel`) would still pass. The card says "at its old width". Add a drag of the panel edge (as the existing drag tests do), fold, unfold, and assert the dragged width.

3. src/ui/app/tests/layout.rs:196-231 — the loop never asserts that the strip is the *only* thing left, or that the other panel is untouched by folding one. Folding the left panel also moving the right width is not caught. Minor; assert the other side's width is unchanged.

4. src/store/settings.rs:8,182-202 — panel state is stored as pseudo `db_settings` rows with `server_name = ""`. No test that a real database key cannot collide with or surface such a row (e.g. a `DbKey { "", "connections" }`) and nothing asserts panel rows stay out of `confirm_writes` consumers. Low risk; the store test only checks panel-vs-panel independence. Also the doubled `set_panel_collapsed(.., true)` call tests upsert, which is fine, but the comment on the test ("or folding one panel folds the other") is the only claim of the second assertion.

5. src/ui/app/view.rs:set_folded — the error branch (`settings_error = "panel state is not saved: …"`) is untested. The suite already has a "db_settings refuses inserts" fixture (tests/mod.rs:810); one test would pin that a failing save is surfaced but the panel still folds.

6. tests/uat/panels.rs — `#[ignore]` UAT covers the strip visibility criterion via `sees_exactly`, but it checks label presence only, not that the strip is on screen / clickable beyond `click`. Acceptable for the UAT criterion; screenshot step exists. No finding beyond noting it was not run here.

Shortcut test (layout.rs:233-260) is sound: it fails if Alt is swallowed by the plain shortcut, and covers toggle-back and the stored value. Not covered: Cmd+Alt+B first with both panels open (order dependence) — optional.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
