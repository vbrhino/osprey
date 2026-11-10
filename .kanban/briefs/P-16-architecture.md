# Review brief P-16 — facet: architecture

You review ONE facet of card P-16. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want completion while I type, Ctrl+L for a plan and F12 for a definition, so that the editor works like a database IDE.

## Scope

- `src/ui/editor.rs`: `EditorAction`, new `show`, popup, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- handling the actions (P-18, P-21)

## Acceptance criteria

- [ ] `show` returns `Run` on Ctrl+Enter / Run button, `Explain { actual: false }` on Ctrl+L, `Explain { actual: true }` on Ctrl+Shift+L, `GoToDefinition` on F12 with the identifier at the cursor
- [ ] typing a word character or Ctrl+Space opens a popup of up to 12 candidates below the cursor; Up/Down select, Tab/Enter accept (replacing the returned range), Esc closes; typing filters live; Enter with the popup open does not insert a newline
- [ ] accepting moves the cursor to the end of the inserted text
- [ ] an `Explain` button next to `Run`
- [ ] the pure parts (applying a candidate to text + cursor) are tested


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-16 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/ui/editor.rs` (card's file) and `src/ui/app.rs` (compile fix for the new `show` signature). No `Cargo.toml`, `lib.rs` or `mod.rs` change. `EditorAction` and `Editor::show(&mut self, ui, catalog: &[CatalogObject]) -> Option<EditorAction>` match `architecture.md` exactly. New helpers (`Completion`, `Keys`, `request_keys`, `apply_candidate`, `popup_pos`, `show_popup`) are private, no traits or generics. Completion runs `ui::complete::complete` on the UI thread over an in-memory slice, only when triggered or open: no blocking, no channels, no shared state. `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (458 passed).

Findings:

- `src/ui/app.rs:894-895` — the new comment says "the plan and definition requests need the objects of the current database"; an Explain needs no catalog objects (P-21 wires it, P-18 wires the catalog and definition). Misleading for the cards that pick this up; reword to "Explain and GoToDefinition are handled by P-21/P-18" or drop it. Non-blocking.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
