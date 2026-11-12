# Review brief F-24 — facet: code-guidelines

You review ONE facet of card F-24. You do not fix anything; you do not commit.

## The card
## Story

As a DBA, I want to end a runaway session from the activity view after a clear confirmation, so that I can unblock others.

## Scope

- Activity row → Kill: dialog with session, login, host, open transactions, statement; Confirm sends `KILL <id>` through the gate

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim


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

# F-24 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

- src/ui/app/follow.rs:91-97 — `follow_link` destructures `tab.table()` in its first `let ... else`; an Activity result sits in a `TabSource::Free` tab, so `table` is None and the fn returns before the new `link == targets.len()` branch. `follows_of` also returns early for non-table tabs (empty `targets`). The Kill entry is drawn (view.rs `kill_link`) but clicking it does nothing; tests call `kill_session` directly and never go through `follow_link`. Feature unreachable in the app.
- src/ui/app/follow.rs:98-102 — kill dispatch smuggled into the foreign-key follow path via index arithmetic (`link == targets.len()`), coupled to the order `kill_link` is appended in view.rs. Fragile; better a distinct `GridAction`/dispatch before the table lookup (fixes the point above too).
- src/ui/app/kill.rs:48-62 — `cell` closure allocates a `String` per column (`str::to_owned`) and `shown` allocates again, then statement is collected into another `String`. Borrow `&str` from `set` instead; only the final `format!` needs to allocate. Not hot, minor.
- src/ui/app/kill.rs:117-118 — `kill.clone()` twice in `send_kill`; `title`/`set_text` could take one clone and move `kill` into `send_run` after (already moves last, so only one clone is needed: `tab.title = kill.clone(); tab.editor.set_text(kill.clone())` → second can borrow if the API allows).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
