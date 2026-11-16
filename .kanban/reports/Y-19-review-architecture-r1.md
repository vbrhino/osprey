# Y-19 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` (1593 passed) all green.

Findings:
- none blocking. The change stays in `ui/icons.rs`, `ui/conn_tree.rs` and one test helper in `ui/app/tests/profile_tls.rs`. No `Cargo.toml`, `lib.rs` or `mod.rs` change. No new abstraction: `kind_glyph` is a private 8-line match that reuses `theme::icon_label` (same pattern as the lock and plugs). No threading impact.
- src/ui/app/tests/profile_tls.rs:31 — touches a test outside the card's two files. Needed: the tree row now also carries the text "SQL Server", so `get_by_value` became ambiguous. Narrowing the query to the ComboBox role is minimal. Acceptable.
- src/ui/conn_tree.rs:309 — the match on `Kind` has no wildcard, so a new `Kind` fails to compile here. Intended; no action.

VERDICT: accept

KANBAN-DONE Y-19
