# Review brief A-13 — facet: code-guidelines

You review ONE facet of card A-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output and row counts, so that I see what a script did.

## Scope

- worker collects info messages and per-statement row counts per query; a Messages tab next to the results
- all errors of a batch, not only the first

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `PRINT 'hello'; SELECT 1` shows `hello` in Messages
- [ ] live: an UPDATE under the override shows `n rows affected`
- [ ] two errors in one batch both show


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

# A-13 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` — all clean. No `#[allow]` added.

Findings:
- src/ui/app/view.rs:767-768 — `show_messages` follows the closing `}` of the previous fn with no blank line — every other fn in the file has one; rustfmt does not flag it, but it breaks the file's layout.
- src/ui/app/events.rs:288-293 — `TabMessage::Error(message.clone())` is allocated on every QueryFailed, even when the dedupe finds it already filed; also `contains` then `push` moves the clone. Minor (cold path); could compare against the last `Error` entry by `&str` and clone only on push.

No dead code, no match-vs-if-let issues, new `Event`/`ResultsTab` variants are covered exhaustively.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
