# Y-61 review — code-guidelines, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo clippy -- -D warnings` clean; `cargo test -q` green (2060 passed). No `#[allow]` added.

## Findings (all minor, none blocking)

- src/ui/conn_tree.rs:~168 (`Panel::show`) — `speed_scope` already finds the link, then `links.iter_mut().find(..)` looks it up again. Two scans of `links` per frame; return the index (or do the lookup once) — avoidable duplication.
- src/ui/conn_tree.rs `SpeedSearch::rank` — each hit clones `database`, `schema`, `name` (3 `String`s per hit, up to every loaded object for a one-letter query). Runs once per keystroke, not per frame, so it is off the hot path; storing `(db index, object index)` and borrowing from `explorer` would drop the allocations. Taste, not a defect.
- src/ui/conn_tree.rs `take_keys` end — `if query.is_empty() { hits.clear(); at = 0 }` repeats what `rank` does for an empty query; the two paths can drift. One owner is enough.
- src/ui/conn_tree.rs `SpeedSearch.ranks` — a counter that production code increments only so a test can read it. Acceptable for the perf criterion; consider `#[cfg(test)]` on the field and increment.
- src/ui/palette.rs `matched_span` — `starts_with(..).then(|| find_ignore_case(..))?` returns `Option<Option<_>>` through `?`; works but obscure. `if !starts_with(..) { return None }` reads straighter. Also: a multi-word query ("ord li") is ranked by word-start in `rank` but `matched_span` only does a plain substring, so such a hit shows no highlighted span. Behaviour gap, not a defect for the card's criteria (`paa5`, `dbo.paa`).
- src/ui/explorer.rs `loaded_objects` — builds a `Node::Contents { database: database.clone() }` key per database (a `String` clone each) just to probe `loaded`; once per keystroke, fine.

## Checked, fine

- `match` used for hit/no-hit and key handling; `let … else` / `if let` chains used where a single case.
- Tooltip registered only under hover, with the reason in a comment.
- Generic `rank<T: Searched>` keeps one ranking for palette and tree; final name tiebreak present and tested.
- No dead code found; doc comments say what is true now, no history phrasing.

VERDICT: accept

KANBAN-DONE Y-61
