# N-20 review — code-guidelines, round 2

Scope: fix commit `24c443b` against round-1 findings. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (247 passed): green. No `#[allow(..)]` added.

## Round-1 findings

| # | Finding | Status |
|---|---------|--------|
| 1 | `show_panels`: `String` clone per frame | fixed: `map(|c| c.database.as_str())` passed directly |
| 2 | `reload_history`: `filter().to_owned()` | fixed: `read_history(&self)` borrows the filter |
| 3 | `reload_history_of_context`: `DbKey` clone | fixed: read/apply split (`read_history` / `set_history`), no clone |
| 4 | `history_error` never cleared on a successful read | fixed: `set_history` clears it on `Ok` |
| 5 | test name typo `emptyies` | fixed |
| 6 | `click_at` doc describes the caller | fixed |
| 7 | `text_rect` name and hard-coded message | fixed: `text_center`, `panic!("{wanted} is drawn")` |

## New defects from the fix

None in this facet.

Outside this facet (not a reason for rework here): `an_explored_answer_fills_the_tree_and_is_not_asked_again` dropped its `Status::Idle` and `sets.is_empty()` assertions. Those were the direct check that a consumed `Explored` never reaches the session (AC 1). Test-coverage reviewer to judge.

VERDICT: accept

KANBAN-DONE N-20
