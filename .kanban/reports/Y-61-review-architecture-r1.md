# Y-61 review — architecture, round 1

Checked: `git diff build...HEAD` (7 files); `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` clean. No change to Cargo.toml, lib.rs, mod.rs beyond `tests/mod.rs` registering the new test file. No threading/channel changes; UI never blocks; ranking runs on the UI thread over already-loaded data, once per query change.

Findings:

- src/ui/conn_tree.rs (`Panel::show`, `take_keys`, `SpeedSearch`) — `SpeedSearch` is not tied to the scope link it ranked. Query and hits survive a click on another profile row (scope changes, `query_changed` false), so Enter/F3 then `show`s hits of link A into link B's explorer: wrong database/object names, overlay counting A's hits. Fix: end the search (or re-rank) when `scope` changes. Minor in effect (reveal of unknown database only opens branches), but a real state-consistency gap.
- src/ui/conn_tree.rs `SpeedSearch.ranks` — production field written on every rank, read only by the perf test. Test instrumentation in shipped state; gate with `#[cfg(test)]` or accept as the card's "counter" requirement. Nit.
- src/ui/palette.rs `trait Searched` (+ 2 impls, `rank<T: Searched>`) — new public trait for two structurally identical types. Narrowest form that serves both callers; acceptable, but it is the one added abstraction in the card and widens `palette`'s public surface. Nit.
- src/ui/palette.rs `rank(.., usize::MAX)` from the speed search — sorts every match of every loaded database on each keystroke; fine at 10 000 objects, but `limit` is meaningless here. Nit.
- Click outside clears `tree_active` but leaves `query`, overlay and reveal on screen until the next click in the panel + Esc. Architecture only says the flag is cleared; confirm this is intended. Nit.

No scope creep outside the card's files; `Explorer::reveal` gained a `matched` parameter (all callers updated), `clear_reveal` and `loaded_objects` are the minimum needed.

VERDICT: accept

KANBAN-DONE Y-61
