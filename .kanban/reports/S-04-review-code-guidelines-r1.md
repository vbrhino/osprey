# S-04 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all clean. No `#[allow]` added.

- src/ui/app/search.rs:112 (`active_search`) — clones the whole `IndexQuery` and rebuilds the type map (cloning every name/type `String`) just so callers can read the types — `add_index_column_filter` (l.170) and `add_index_value_filter` (l.192) discard the query and then re-borrow it from the tab. Return only the types there (call `index_types` with the tab's profile/index) — needless allocation, minor (user-action path, not per frame).
- src/ui/app/search.rs:154 (`sort_index_tab`) — runs `query.console(&types)` as a pre-check, then `run_index_query` translates the same query again. Duplicate work; let the pre-check be the only translate or restructure so the request is reused. Minor.
- src/ui/app/search.rs:123–128 (`run_index_query`) — `request` cloned twice (`set_text(request.clone())`, `clone_from(&request)`) before the move into `run`. Minor.
- src/ui/app/search.rs:176/198 — `add_index_column_filter` / `add_index_value_filter` duplicate the "types → es_type → push chip" skeleton; fold the shared `active_search` + tab `index.as_mut()` dance into one helper. Taste, not a defect.

No defects in this facet; findings are allocation/duplication nits.

VERDICT: accept
KANBAN-DONE S-04
