# Review brief Q-15 — facet: architecture

You review ONE facet of card Q-15. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to keep several connections open and switch between them by switching tabs, so that I move between databases without reconnecting.

## Scope

- `src/ui/app.rs` + `src/ui/app/**`: `links: Vec<Link>` keyed by profile id, active link = active tab's

## Out of scope

- the tree UI (Q-16, Q-17)
- Redis (Q-23)

## Acceptance criteria

- [ ] connecting profile B while A is open keeps A open; each has its own worker (tests spawn fakes through an injected spawner `Box<dyn FnMut() -> WorkerHandle>` in `with_worker`)
- [ ] `drain_events` drains every link; rows of B's query land in B's tab while A's query runs (tested)
- [ ] the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI context follow the active tab's link (tested: switching tabs switches the history list)
- [ ] Run in a tab bound to a profile that is not open connects it first and runs when `Connected` arrives (tested)
- [ ] the confirm and override dialogs remember the profile id and send to that link only (tested: switching tabs while the dialog is open still sends to the original link)
- [ ] Disconnect closes only the active link; its tabs keep their results (`Tabs::disconnected`)
- [ ] on exit every link's worker is shut down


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

# Q-15 review — architecture (r1)

Scope: `git diff build...HEAD` (5 commits). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (787 passed).
Threading holds: one `worker::spawn` per link via the injected `Box<dyn FnMut() -> WorkerHandle>`, `try_recv` per link per frame, `std::sync::mpsc` only, dropped link = dropped sender = worker loop ends, `on_exit` sends `Shutdown` to every link. No new traits/generics in production code.

## Findings

1. `src/ui/app.rs:447-448` — `Event::ContextChanged` of any link loads that link's history into the single `HistoryPanel`, whether or not the link is the active tab's. `sync_shown_link` (`view.rs:372`) does not fix it: `shown` already equals the active profile, so it returns early. Scenario: B runs a script with `USE other` (or a cancel reconnects, or B is still connecting when the user clicks back to A's tab), B's `ContextChanged` arrives while A's tab is on screen, and A's tab now shows B's query log until the next tab switch. Why it matters: it breaks architecture.md:737 ("history … follow[s] the active link") and AC 3. Fix: in `ContextChanged`, reload history only when `Some(profile_id) == self.shown` (or the active profile). The same applies to the global `use_error` that a background link sets or clears at `app.rs:427,440,467`.
2. `src/ui/app/connection.rs:75-86` — `with_link` takes the link out of the `Vec` and puts it back so the closure can also get `&mut Self`, but none of the 7 callers uses that argument (`|_, link|` everywhere). It is an abstraction nobody needs. It also does a Vec remove/insert for every event, `Rows` batches included (`app.rs:491`), and while the closure runs, `self.link(profile_id)` would wrongly return None. Fix: replace it with `link_mut(profile_id).map(|link| …)`.
3. `src/ui/app/view.rs:275` + `view.rs:300-310` — `show_tab`'s `bool` is ignored. If the question's tab no longer exists, the loop leaves the *last* tab active, and `send_run` starts the confirmed script there whenever that tab is unbound or belongs to the same profile (`Tabs::start` accepts a `None`-profile tab). The modal makes this hard to reach, but the confirm path should rely on the invariant, not on the modal. Fix: `if !self.show_tab(question.tab) { return; }`. Separately, `self.tabs.saved().len()` clones every tab's buffer only to get a count. Use the strip's length, or a `Tabs` lookup by id in the card that owns `tabs.rs`.
4. `src/ui/app.rs:150-156`, `connection.rs:47-61` — `active: Option<i64>` mirrors `tabs.active().profile_id`, and `active_profile_id(&mut self)` is called for its side effect (`app.rs:662`, `view.rs:305`) to refresh it. `active_link()` reads a value that can be stale, which is the failure mode behind finding 1. Fine as a borrow-split workaround (`Tabs::active` is `&mut`), but `active_link()` should then read only from points that are known to be fresh. Document that, or derive the value through a `&self` getter on the tab. Non-blocking.
5. `src/ui/link.rs:26-29`, `src/ui/conn_tree.rs:240,334` — files outside the card's scope (`ui/link.rs` = Q-13, `ui/conn_tree.rs` = Q-16) are edited. The change (`profile: Option<Profile>` → `Profile`) brings `Link` in line with architecture.md:897, and the `conn_tree.rs` edit only keeps the code compiling. Acceptable, but the card should say so explicitly so Q-16 does not undo it. Non-blocking.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
