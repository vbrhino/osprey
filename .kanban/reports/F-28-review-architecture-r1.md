# F-28 review — architecture, round 1

Checked: `git diff build...HEAD` (9 files), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.

Findings:
- src/ui/app/index_details.rs:96-130 — two consecutive `impl App` blocks — merge into one — cosmetic only.
- src/ui/app/index_details.rs:63 — `apply` scans all entries to match a query id — fine at this size; no action.
- src/es/worker.rs:302 — `index_details` sends 4 GETs sequentially on the worker thread; blocks only the ES worker, never the UI — within threading rules.

Placement/threading: DB thread (ES worker) owns the client; UI asks via `EsCommand::IndexDetails` over `std::sync::mpsc`, answers filed by query id (`1<<62`, disjoint from tab ids and `search.rs` `1<<63`). Only GET endpoints (`_settings`, `_mapping`, `_alias`, `_cat`) — all on the read-only allow list. No other module, `Cargo.toml` or `lib.rs` touched; `es/mod.rs` change is the one line needed. No over-engineering: reuses `ResultSet`/`Event`, one store struct.

VERDICT: accept

KANBAN-DONE F-28
