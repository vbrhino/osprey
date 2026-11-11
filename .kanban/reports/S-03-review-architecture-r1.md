# S-03 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (994 passed).
Scope: only `src/ui/tabs.rs`, `src/ui/index_tree.rs` (+ one existing app test updated for the new `Tab.index` type and request text). Signatures match architecture.md:1210-1211. No Cargo/lib/mod changes, no new abstractions, no threading impact.

Findings (non-blocking):
- src/ui/tabs.rs:78 — `sync_table` compares the editor to `query.console(&BTreeMap::new())`; once S-04 builds the text with a real field-type map, the comparison text differs from the written text and a bound tab would detach on its first frame. Matches the card's AC today; S-04 must pass the same types to both write and compare (or compare via a stored last-written text).
- src/ui/tabs.rs:274 — `unwrap_or_default()` would silently give an empty editor if `console` ever errored; infallible for `IndexQuery::new` today, so only a latent hazard.

VERDICT: accept
KANBAN-DONE S-03
