# R-19 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope held: only the card's files (`link.rs`, `conn_tree.rs`, `tabs.rs`, `app.rs`, `app/connection.rs`, `app/panels.rs`, tests). No Cargo/lib/mod changes. No new traits/generics. Channel send via `std::sync::mpsc`, no blocking in the UI.

Findings:
- src/ui/tabs.rs:~1105 — the new index-tab test was inserted between the comment of `open_key_reuses_the_key_tab_of_its_connection_only` and that test; the key test lost its comment and the two comments now stack above the index test — misleading; move the "A key tab reused…" comment back above the key test (cosmetic, not a defect).

Verified against acceptance criteria:
- Tree shown for `Kind::Elastic`; `Send` → `TreeAction::Es` → `send_es` → that link's ES thread; `EsListed`/`EsListFailed` routed to `link.indices.apply` of the event's profile; `reset()` on new connection (app.rs).
- `Open(index)` → `TreeAction::OpenIndex` → `tabs.open_index` (reuse per profile, title = index, script exact) → `run`, same gate as typed requests.
- `TreeAction` follows the `OpenKey`/`Kv` pattern; handler tested.
- Local sort: index tab is an ordinary tab (`order` unchanged); no special-casing needed.

VERDICT: accept

KANBAN-DONE R-19
