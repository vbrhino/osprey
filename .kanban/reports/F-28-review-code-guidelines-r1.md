# F-28 review — code-guidelines r1

`cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` pass. No `#[allow]`, no dead code.

- src/ui/app/index_details.rs:90-91 — `load_index_details` reaches into the store's private-by-intent fields (`by_index`, `next_id`) from a second `impl App` block — put an `ask(profile_id, index) -> Option<(u64, String)>` on `IndexDetailsStore` so the map and id counter stay behind one API.
- src/ui/app/index_details.rs:44,52 — `get` / `retry_failed` allocate `index.to_owned()` for the tuple key; `get` runs every frame via `show_index_details` — per-frame `String` allocation. Nested `HashMap<i64, HashMap<String, _>>` (as `key_kinds` does) allows `&str` lookup.
- src/es/details.rs:195 — test comment says "refresh falling back to a blank", the code falls back to `1s (default)`; comment lies.
- src/es/details.rs:134-136 — `path.clone()` then `format!("{path}.")` : push `path` last (`rows.push(vec![path, ..])` after computing `nested`) to drop one clone. Minor.
- Outside this facet (for the functional reviewer): `flag("doc_values")` defaults to `"true"` (details.rs:132), but `text` fields have no doc_values by default — table over-reports.

VERDICT: accept

KANBAN-DONE F-28
