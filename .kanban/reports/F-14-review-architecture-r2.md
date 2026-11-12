# F-14 review — architecture (round 2, re-review)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` pass (1153 passed).

Round-1 findings:

- Clone per keystroke on the UI thread — fixed to the degree the earlier finding allowed: `start_filter` still does `set.clone()`, but only once the text has stood still `FILTER_DEBOUNCE` (150 ms), not per keystroke. Same cost as a sort click.
- No debounce / no cancel — fixed: debounce in `sync_filter`; shared `AtomicBool` replaced per start, set on supersede and on `drop_filter`; `filter_rows` checks it every `CANCEL_STRIDE` rows; a cancelled thread sends nothing. Thread panics now propagate instead of being swallowed. Tests cover cancel.
- `query_id` missing from `holds` — fixed: `Rows` carries it, and `drain_filters` drops an answer whose tab ran a new query, every frame, whether or not the results area is drawn.
- Sorted-column logic duplicated — fixed: single `local_sort` helper used by `sorted_of`, `order_of`, `view.rs`, `live` and `wanted_rows`.
- `Asking::same_rows` cloning — fixed: split into `Rows` (Copy, compared directly) + needle.
- App-wide filter box — fixed: documented on the field.

New defects from the fixes: none found.

VERDICT: accept

KANBAN-DONE F-14
