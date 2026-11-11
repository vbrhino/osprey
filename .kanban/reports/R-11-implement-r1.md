# R-11 implement r1

## Changed
- `src/ui/link.rs`: `Link::is_kv()` replaced by `Link::kind() -> Kind` (matches on `Backend`).
- `src/ui/app/connection.rs`: `kind(profile_id)` moved here (from `run.rs`, now asks the link); `tab_caps() -> Caps` replaces `tab_is_kv()`; `disconnect_link` matches on kind; `request_databases` asks `caps.databases`.
- `src/ui/app/panels.rs`: `request_catalog` asks `caps.catalog`; editor completion asks `tab_caps().completion`.
- `src/ui/app/run.rs`: plan gate asks `caps.explain`; execute matches on `Kind` (Redis vs SQL command).
- `src/ui/conn_tree.rs`: tree branch asks `caps.catalog` (outside listed boundaries, but the only remaining `is_kv` use).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green, 902 passed, 0 failed. `grep -rn is_kv src`: empty.

## Open
- Caps `ai`, `palette`, `table_tabs` have no former `is_kv` branch in src, so none asked.

KANBAN-DONE R-11
