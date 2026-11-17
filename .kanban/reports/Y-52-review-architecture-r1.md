# Y-52 review — architecture (round 1)

Checked: `git diff build...HEAD` (examples/perf_load.rs, src/ui/app/panels.rs, src/ui/tabs.rs). `cargo fmt --check` ok; full `cargo test -q` green (2012 passed); Y-52 changes only add tests, existing Y-22 tests are only rewired onto the new fixture (`owner_of` → `profiles()`), assertions untouched.

Scope fit: only the three files, no Cargo.toml / lib.rs / mod.rs change. `TabOwner<'a>` borrows `&str`; `Bar.by_id` map rebuilt on count/revision change; `Bar.folders` rebuilt when tab bindings or profiles change. Single mutation point of `App::profiles` (`reload_profiles`, connection.rs:591) bumps `profiles_revision`, so the cache cannot go stale. No threading impact.

Findings:

- src/ui/tabs.rs:2358 — blank line between `drawn` helper and the `dots` doc comment was deleted — nit, readability only; restore it.
- src/ui/tabs.rs:`Bar::refresh` — `tabs_are_new` walks all tabs every frame (O(tabs) compare, no allocation) — acceptable, within the card ("a lookup per tab"); no action.
- src/ui/tabs.rs:`show_bar` — still allocates one `Vec<Option<TabOwner>>` per frame — acceptable (no String clones, which is the card's scope); no action.

No defects in this facet.

VERDICT: accept

KANBAN-DONE Y-52
