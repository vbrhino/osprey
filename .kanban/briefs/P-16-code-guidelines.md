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

# P-16 review — code-guidelines, round 2

fmt, clippy `-D warnings`, tests: clean.

Round-1 findings:
- `probe_range` debug test — fixed (gone).
- `mem::take` of `self.text` — fixed (`TextEdit::multiline(&mut self.text)`, editor.rs:154).
- `candidates.get(selected).cloned()` — fixed (borrowed, editor.rs:171, :191).
- `request_sql(true, ..)` flag — fixed (`request` fn, no bool-literal flag).
- implicit early-return priority — fixed (`request` documents order: explain, run, definition).

New defect from the fix:
- src/ui/editor.rs:236 (`request`) — `sql_to_run(text, selection).to_owned()` runs every frame, even when no key/button fired; copies the whole editor buffer per frame (plus `self.selection.clone()` at the call site). Hot-path allocation the guideline forbids. Compute `sql` only inside the branches that need it (explain / run), or return early when nothing was triggered.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
