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

# P-24 review — code-guidelines (r2)

fmt and clippy clean; no `#[allow]`.

## r1 findings

1. Chunk clone for the count — fixed. `add_rows` returns the rows taken and the app adds them to the session; a stale or dropped chunk returns 0.
2. Tab identity — NOT fixed. `ShownTab` is still `ptr::from_ref(tab).addr()` plus the title.
   - Closing a tab before the active one moves the surviving tab's address, so its tab/widths/cell/script reset.
   - Close + add can give a new tab the same address and the same `Query N` title (`default_title` takes the lowest free N), so it inherits the old state.
   - New: `shown_tab` clones the title `String` every frame (`show_tab_results`) and on every `Plan` event.
   - Fix: a `u64` id on `Tab`, issued by `Tabs`, compared instead.
3. `&mut Tab` helpers — partly fixed. `set_of`, `slot_index` and `slot_count` take `&Tab` and the `Plan` arm is documented. Read-only paths (`show_status`, `query_status`, `show_result_menus`, `copy_set`) still need `&mut self` because `Tabs::active`/`running` return `&mut`. Not blocking.
4. `streaming` — fixed (`.filter`).
5. Duplicate run guard — fixed (`refused_while_running`).
6. `result_slots` per-frame allocation — unchanged, low priority, not blocking.

## Verdict

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
