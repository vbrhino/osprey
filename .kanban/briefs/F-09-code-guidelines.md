# Review brief F-09 — facet: code-guidelines

You review ONE facet of card F-09. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to save a plan and open one a DBA mailed me, so that plans travel like in SSMS.

## Scope

- Save on any plan; File → Open / drop a `.sqlplan` opens the plan view without a connection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a saved file is the XML as received
- [ ] opening needs no connection; malformed XML shows a message, no panic (tested)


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

# F-09 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/app/plan_file.rs:60,63 — `PlanFiles.documents` is never pruned when a tab closes (`Tabs::close` knows nothing of it) — every closed tab keeps its showplan XML for the app's life; remove entries on close (or key the bytes on the tab itself).
- src/ui/app/plan_file.rs:~137 — `save_plan_to` clones all documents (`.cloned().unwrap_or_default()`) just to loop — needless copy of potentially large XML; borrow, collect the first error, then set `plan_error` after the loop.
- src/ui/app/plan_file.rs:~186-203 — `decode` copies the input again (`rest.to_vec()`, `bytes.to_vec()`) before `String::from_utf8`; use `std::str::from_utf8(..).map(str::to_owned)` / return `Cow<str>` (the buffer is then copied once, not twice). Also `as_chunks::<2>().0` silently drops a trailing odd byte of a UTF-16 file; reject it instead.
- src/ui/app.rs:~784 — `xml.iter().map(|d| d.as_bytes().to_vec()).collect()` allocates a second copy of every document per Plan event; hand `keep` the strings (or `into_bytes` where `xml` is owned).
- src/ui/app/plan_file.rs:20-24,31-48 — `Dialog` doc says "a test replaces them" but no test does (tests call `open_plan_file`/`save_plan_to` directly); `open_plan_dialog`/`save_plan_dialog` and the replaceable fn pointers are untested indirection. Fix the comment or add the test.
- src/ui/app/view.rs:162 — `show_menu` is added without a blank line before its doc comment (follows the file's local style, but diverges from the rest of the impl) — nit.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
