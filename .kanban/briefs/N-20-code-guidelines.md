# Review brief N-20 — facet: code-guidelines

You review ONE facet of card N-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the object tree on the left and my query log on the right of the editor, wired to the server and the store, so that I browse, star, load and re-run without typing.

## Scope

- `src/ui/app.rs`: explorer and history panels, event routing, actions, tests

## Out of scope

- new features beyond the two panels

## Acceptance criteria

- [ ] events go to `explorer.apply` first; only events it does not consume reach the session
- [ ] on `Connected`: `explorer.reset()` and the `Databases` request is sent; on `Disconnected`: `reset()`
- [ ] on `ContextChanged`: the history panel reloads for the new key with its filter (limit 500), and favorites reload with `favorite_tables(server_name)`
- [ ] explorer actions: `Send(cmd)` → worker; `InsertSql(sql)` → `editor.set_text`; `ToggleFavorite` → `set_favorite_table` for `DbKey { server_name, database }` then favorites reload
- [ ] history actions: `Load` → editor; `Run` → editor + run; `SetFavorite`/`Delete` → store, then reload; `FilterChanged` → reload
- [ ] a `UseFailed` shows in the status line in red
- [ ] left `SidePanel` (resizable, default 260 px) explorer, right `SidePanel` (resizable, default 320 px) history, both only while connected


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

# N-20 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/ui/app.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (240 passed): all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/app.rs:285-289` (`show_panels`): `current_db` clones `context.database` into a new `String` every frame. This is the hot path the brief names. `Explorer::show` takes `Option<&str>`, and edition 2024 closures capture disjoint fields, so a borrow compiles: `self.session.context.as_ref().map(|c| c.database.as_str())`. The borrow ends before `apply_explorer_action` runs.
- `src/ui/app.rs:139` (`reload_history`): `self.history.filter().to_owned()` allocates for nothing. `self.history` and `self.store` are separate fields, and the returned entries are owned, so `let filter = self.history.filter();` borrows instead. This path is event-driven, not hot: minor.
- `src/ui/app.rs:156` (`reload_history_of_context`): clones the whole `DbKey` (two `String`s) to get around the `&mut self` borrow. That is acceptable off the hot path. Another option is to have `reload_history` take `&self.store` and `&mut self.history` (or return the result) so it can borrow. Minor; same pattern as `toggle_favorite:202-206`.
- `src/ui/app.rs:145-148` vs `169-171`: `reload_favorites` clears `favorites_error` when it succeeds, but `reload_history` never clears `history_error`. A read that fails once stays red in the status line after later reads succeed. The two reload helpers that sit side by side should treat errors the same way.
- `src/ui/app.rs` test name `a_new_connection_starts_the_tree_over_and_a_disconnect_emptyies_it`: typo, "emptyies" should be "empties".
- `src/ui/app.rs` test helper `click_at`: its doc says "A click on the filter box of the query log", but the function clicks at any `pos`. The doc comment describes the caller, not the helper.
- `src/ui/app.rs` test helper `text_rect`: the name says rect but it returns a `Pos2` (the centre). Its `expect("the filter box is drawn")` hard-codes one caller even though `wanted` is a parameter. Rename it (`text_center`) and make the message generic (`"{wanted} is drawn"`).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
