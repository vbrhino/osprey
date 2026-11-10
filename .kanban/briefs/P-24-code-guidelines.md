# Review brief P-24 — facet: code-guidelines

You review ONE facet of card P-24. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want tabs in the editor area, results that stay with their tab, pinned sets, and my tabs back after a restart.

## Scope

- `src/ui/app.rs`: tabs wiring, tests
- `src/ui/session.rs`: remove `sets`; `Rows` only adds to the running row count; `ResultStarted` no-op for the session

## Out of scope

- anything else in session.rs

## Acceptance criteria

- [ ] `Rows`/`ResultStarted` go to `tabs.running(query_id)`; a tab that is gone drops them; an `append` `CapacityError` fails the query in that tab (`result too large`)
- [ ] the session keeps `query_id`, `status`, `server`, `context`; the status line shows the running tab's status
- [ ] each tab shows its own result tabs, plan tab and pinned sets (pinned as extra result tabs with a 📌 and a close button)
- [ ] a `Definition` answer opens in a new tab titled after the object
- [ ] tabs are saved (`save_tabs`) on exit and every 30 s when changed; restored on start
- [ ] a run is refused while another tab runs (status: `another query is running`)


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

# P-24 review — code-guidelines (r3)

fmt and clippy clean; no `#[allow]`.

## r2 findings

1. Chunk clone for the count — still fixed. `add_rows` no longer returns a count; the app counts `rows.row_count()` before the chunk moves.
2. Tab identity — NOT fixed, and the replacement adds a defect.
   - src/ui/app.rs:728 — `ShownTab` is still `ptr::from_ref(tab).addr()`, now with the tab count instead of the title. This is a heuristic, not an identity:
     - Closing a tab before the active one moves the survivor's address and changes the count, so its tab/widths/cell/script reset.
     - Close + add of another tab keeps the count and can reuse an address, so state carries over to the wrong tab.
   - src/ui/app/view.rs:54 — new: `self.tabs.saved().len()` runs every frame in `show_tab_results`. `saved()` builds a `Vec<SavedTab>` with a clone of every title and every SQL buffer. That is a full copy of all editor text per frame, only to read a length. It is worse than the per-frame title clone it replaces. Use `Tabs::len()` at the least.
   - Fix (asked for in r1 and r2): a `u64` id on `Tab`, issued by `Tabs`, compared instead.
3. `&mut Tab` helpers — unchanged from r2, not blocking.
4. `streaming` — fixed.
5. Duplicate run guard — fixed.
6. `result_slots` per-frame allocation — unchanged, not blocking.

## Verdict

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
