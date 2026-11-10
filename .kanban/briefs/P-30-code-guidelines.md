# Review brief P-30 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-30 review — code-guidelines r1

fmt, clippy `-D warnings`: clean.

- src/ui/ai_panel.rs `show_controls` (`asked_by_key = focused && consume_shortcut`) — Ctrl+Enter is not gated by `usable.ask`; only the button click is. While a request runs (box keeps focus, `usable.ask == false`) Ctrl+Enter yields `presses.ask` → `AiAction::Request`, a second command while the panel follows the first id (the very scenario `running_leaves_only_cancel_usable` guards against; AC: only Cancel while running). Fix: `asked_by_key = usable.ask && focused && ...` (compute `usable` first), add a test with a running panel + Ctrl+Enter.
- src/ui/ai_panel.rs `show_answer` — `let mut action = None; ... return action;` returns a known `None`; write `return None` / init `action` after the early return.
- src/ui/ai_panel.rs `show_answer` — `sql_blocks(&self.answer)` re-parses and allocates a `Vec<String>` every frame while streaming, then `show_block` clones again on click. Acceptable for UI sizes; note only (no change required).
- src/ui/ai_panel.rs test `a_blank_question_or_a_missing_provider_usables_no_task` — name is garbled ("usables"); rename e.g. `a_blank_question_or_a_missing_provider_allows_no_task`.
- src/ui/ai_panel.rs `Presses` / `Usable` — six parallel bool fields each, the button row repeats the same `add_enabled(...).clicked()` six times; table-driven (array of (label, enabled)) would shrink it. Taste, not a defect.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
