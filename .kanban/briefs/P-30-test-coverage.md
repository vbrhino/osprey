# Review brief P-30 — facet: test-coverage

You review ONE facet of card P-30. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want an AI panel where I ask in plain words or press Explain/Optimize/Format/Fix, see the answer stream in, and put its SQL into my editor with one click.

## Scope

- `src/ui/ai_panel.rs`: `AiPanel`, `AiAction`, tests

## Out of scope

- context building and enforcement (P-31)

## Acceptance criteria

- [ ] a provider combo (default preselected; providers the profile may not use are not listed — the app passes the allowed ones), a multi-line input, buttons `Ask` (Ctrl+Enter in the input), `Explain`, `Optimize`, `Format`, `Fix error` (enabled only with an error), `include results` checkbox (off by default, reset after each request), `Cancel` while running
- [ ] the answer streams in as text; each SQL block (from `sql_blocks` on the text so far) renders as a code box with `Insert`, `Replace`, `Run` buttons
- [ ] `apply` appends only chunks of the current request; `Done`/`Failed` end it (failure shown in red)
- [ ] no providers: the panel says `Configure an AI command in Settings`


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

# P-30 review — test-coverage (r1)

Ran `cargo test -q`: 403 passed. Findings below.

1. src/ui/ai_panel.rs:184-185 — `presses.ask = clicked() || asked_by_key` bypasses `usable.ask`. Ctrl+Enter while a request runs (Ask button disabled) still yields `AiAction::Request`, so a second command starts. No test covers Ctrl+Enter with `request_id` set. `ctrl_enter_asks_only_while_the_question_box_has_focus` only covers focused vs unfocused on an idle panel. Add a frame test with `asking()` plus Ctrl+Enter that expects `None`. This is a probable defect, not only a gap. Same for a blank input with Ctrl+Enter (the `pressed_task` guard covers it, but nothing at frame level asserts it).
2. src/ui/ai_panel.rs:322-343 — the AC "each SQL block renders as a code box with `Insert`, `Replace`, `Run`" has no test. Nothing checks that a click yields `Insert(block)`, `Replace(block)` or `Run(block)` with the right text. Swapped variants, or every button emitting the same action, would pass. Nothing checks that one block appears per `sql_blocks` entry (two blocks, click the second's Run → its SQL). `show_block` is a `show*` fn, but this mapping is the card's core behaviour. A frame test with a pointer click on a button's rect (found via the shapes or a response id) would catch it.
3. src/ui/ai_panel.rs:224-245 — no test that the streamed answer text appears or that blocks are derived from the text so far (a half-open fence mid-stream, then closed). The AC "SQL block from `sql_blocks` on the text so far" is untested at panel level. Failure "shown in red" is also untested (`error_fg_color` label present after `Failed`, gone after `started`).
4. src/ui/ai_panel.rs:208-221 — the provider combo is untested: that only the passed providers are listed, and that a choice in the combo reaches `provider_id` of the request. `a_request_carries_the_row_flag_and_the_selected_provider` calls `action()` directly with a hand-fed provider id and never goes through `self.provider`. A combo wired to the wrong field passes.
5. src/ui/ai_panel.rs:220 — the `include results` checkbox is not tested end to end. The default off is only implied by `include_rows: false` in the Ctrl+Enter test. Nothing checks that ticking it reaches the request (only `action()` is fed `true` by hand), nor that it resets after a request. `started` resets it, but no test goes through the app flow (tick, request, `started`, untick).
6. src/ui/ai_panel.rs:536-584 `each_button_asks_for_its_own_task` — each case has a single press. Priority among simultaneous presses (explain+format, etc.) is untested. Low value, so optional.
7. src/ui/ai_panel.rs:145-156 `select_provider` — the `id: None` provider case is untested (the combo would show `no provider` while `usable` blocks everything). Minor.
8. src/ui/ai_panel.rs:496-500 `fix_error_is_usable_only_with_an_error` — OK on its own. The `has_error` flag is never passed `true` through `show` (`frame` hardcodes `false`), so the wiring of `has_error` into `usable` is untested. A swapped argument order in `usable(...)` (the `has_error`/`running` bools) would pass every test except through `show`. Add a `frame` parameter for `has_error`.

Tests that catch no plausible bug: none clearly redundant. `a_blank_question_or_a_missing_provider_usables_no_task` and `running_leaves_only_cancel_usable` overlap slightly but assert different branches.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
