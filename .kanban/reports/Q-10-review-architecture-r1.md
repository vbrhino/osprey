# Q-10 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/ui/tabs.rs` (no other module, Cargo.toml, lib.rs). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (662 passed).

Scope/fit:
- `Tab.table`, `Tab.order`, `Tabs::open_table`, `Tab::sync_table` all inside the file the card names; no new traits/generics; `same_table` is a small private helper.
- `fresh_tab` struct literal is the only construction site, so no caller fallout.
- `start` clears `order`; `select` leaves it, so the local sort survives tab switches. Tested.
- `open_table` never reuses a free query tab (`table: None` never matches). Tested.
- `sync_table` is pure, keeps the table when `sql()` is Err (unfinished filter). Tested.
- No threading/channel/DB-thread impact.

Findings (non-blocking):
- src/ui/tabs.rs:~45 `sync_table` has no caller yet; the "after a frame" invocation is outside this card's scope (app wiring), so it must be picked up by the card that wires table tabs (Q-12/Q-24). Not a defect here.
- `.kanban/architecture.md` ~l.620 still lists the old `Tab` fields; update with the overseer's doc pass, not by this card.

VERDICT: accept

KANBAN-DONE Q-10
