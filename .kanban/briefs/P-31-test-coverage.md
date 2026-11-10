# Review brief P-31 — facet: test-coverage

You review ONE facet of card P-31. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the AI panel next to my editor, fed with the current tab's context, respecting each profile's local-only rule, so that AI help is one click away and never crosses the line I set.

## Scope

- `src/ui/app.rs`: AI thread, panel, settings window, enforcement, tests

## Out of scope

- HTTP providers, tool loop (later)

## Acceptance criteria

- [ ] the right side panel has two tabs: `History`, `AI`; a `Settings` button in the connection bar opens the settings window
- [ ] a request builds `ContextInput` from the active tab (SQL, selection, last error, its first result set, the catalog of the current database), `build`s, `prompt`s and sends `AiCommand::Run`
- [ ] a profile with `ai_local_only` lists only `local` providers; a request with a non-local provider on such a profile is refused before anything runs (tested)
- [ ] `include results` is passed through; without it the context holds no rows (tested by inspecting the prompt sent on the test channel)
- [ ] `Insert` inserts at the cursor, `Replace` replaces the editor text, `Run` replaces and runs through the normal gate
- [ ] the AI thread is shut down on exit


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

# P-31 review — test-coverage (r1)

`cargo test -q`: 604 passed, 0 failed.

## Findings

- `src/ui/app/ai.rs:73` + `src/ui/app/tests/ai.rs:127` — the enforcement is only tested in one direction (local-only profile, non-local provider → refused). Every allowed request uses a local provider on a profile with `ai_local_only: false`. Two plausible bugs pass the whole suite: `if !provider.local` (drops the profile check: a non-local provider is refused on every profile) and `if local_only` (a local-only profile refuses its local provider too). Needed: a local-only profile with the local provider sends `AiCommand::Run`; a normal profile with the non-local provider sends `AiCommand::Run`.
- `src/ui/app/ai.rs:182` + `src/ui/app/tests/ai.rs:105` — `allowed_providers` is only tested with `local_only = true`. A filter of `provider.local` alone (ignores the profile) hides every cloud provider on every profile and passes. Needed: a profile without `ai_local_only` lists both `here` and `cloud`.
- `src/ui/app/ai.rs:50` — AC "`Replace` replaces the editor text" has no test. Swapping it for `insert_at_cursor`, or dropping it, goes unnoticed. Needed: `AiAction::Replace` on a non-empty buffer leaves exactly the new SQL.
- `src/ui/app.rs:877` (`chars_between`) and `src/ui/app.rs:856` (`editor_caret` range) — the selection that reaches the prompt is never derived in a test: `the_selection_and_the_last_error_travel_with_the_request` sets `app.editor_selection` directly (tests/ai.rs:210). A byte/char mix-up in `chars_between` (e.g. slicing `buffer[from..to]`) or a swapped/unordered range passes. `chars_between` is a pure helper; test it with a non-ASCII buffer (`"SELECT 'é' FROM t"`), and with a reversed (primary > secondary) selection through `editor_caret` or one frame of the editor.
- `src/ui/app/ai.rs:122` — AC says the context holds the tab's *first* result set; `without_include_results_the_prompt_holds_no_rows` pushes a single set, so `tab.sets.last()` passes. Needed: two sets with distinct values; the prompt holds the first, not the second.
- `src/ui/app/ai.rs:68` (`PROVIDER_GONE`) and `src/ui/app/ai.rs:94` (`AI_THREAD_STOPPED`) — both refusal paths are untested. A request for a deleted provider id, or a request on a dead AI channel (`ai_without_a_thread()` already gives one), would otherwise fail silently or keep the panel following a request that never answers. Low cost: the fixtures exist.

## Not findings
- Insert at cursor, Run through the gate, include results on/off, buffer+catalog in prompt, stale request ids, side tabs, settings button, save→panel reload, shutdown on exit: each has a test that fails if the behaviour breaks.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
