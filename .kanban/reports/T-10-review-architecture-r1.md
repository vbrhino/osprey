# T-10 review — architecture, round 1

Findings:
- 43 files `src/**/*.rs-E` (~18.6k added lines, e.g. `src/ui/app/tabs.rs-E`, `src/ui/app/tests/tabs.rs-E`) are committed in 755f0e5 — BSD `sed -i ''` backup leftovers, not source. Nothing the card names; "nothing else changes" is violated, and the repo gains 43 duplicate stale copies of modules. Remove them from the commit (`git rm`), keep only the `.rs` edits.
- `src/ui/tabs.rs` `index_mut()` — public accessor beyond the four the card lists (`table`, `table_mut`, `key`, `index`). Needed by the existing callers (search.rs, view.rs), so acceptable; note only.

Checked, no finding:
- `Tab` has no `.table`/`.key`/`.index` field; grep finds no remaining field access.
- `TabSource` enum, accessors and `sync_table` demotion to `Free` are the minimal form; no extra traits or generics.
- `open_table`/`open_key`/`open_index` still focus an existing tab (same lookups via accessors).
- Only `ui/tabs.rs` and its `ui/app` callers/tests change; no Cargo.toml/lib.rs/mod.rs change; no threading change.
- `cargo clippy --all-targets -- -D warnings` clean.

VERDICT: rework

KANBAN-DONE T-10
