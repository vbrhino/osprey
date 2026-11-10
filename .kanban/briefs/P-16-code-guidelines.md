# Review brief P-16 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-16 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests: clean.

Findings:
- src/ui/editor.rs (end of `mod tests`, `probe_range`) — leftover debug test: `println!` only, no assertion, tests nothing — dead code; delete it.
- src/ui/editor.rs `show`, `let mut text = std::mem::take(&mut self.text)` block — needless take/restore; `TextEdit::multiline(&mut self.text)` worked before and `output` does not borrow the buffer — a failing early path would also leave `self.text` empty; use `&mut self.text` directly.
- src/ui/editor.rs `show`, `candidates.get(selected).cloned()` — clones a `Candidate` (three `String`s) only to read `insert`; `candidates` is a separate Vec, so borrow (`.get(selected)`) and call `apply_candidate(&mut self.text, range, &candidate.insert)`.
- src/ui/editor.rs `show`, `request_sql(true, ..)` — bool literal as a flag argument; the explain branch could call `sql_to_run` + non-empty filter directly, or `request_sql` take the trigger as `Option`. Taste.
- src/ui/editor.rs `show`, early `return` on explain and F12 — a Run and an Explain (or F12) in the same frame drops the later one; harmless in practice, but `match`/priority order is implicit. Taste.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
