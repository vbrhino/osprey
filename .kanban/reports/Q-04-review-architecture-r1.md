# Q-04 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (local store table, lines 142-144; interfaces, lines 821-827), `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` (all green).

## Conformance

- Files touched: `store/db.rs`, `store/profiles.rs`, `store/tabs.rs`, plus compile fixes only (`ui/profiles.rs`, `ui/tabs.rs`, test helpers). No `Cargo.toml`, `lib.rs` or `mod.rs` change.
- Signatures match architecture.md exactly: `Kind` (derives, `label`, `parse`), `Profile.kind`, `Profile.color: Option<[u8; 3]>`, `SavedTab.profile_id: Option<i64>`.
- Migration 3 columns, types and defaults match the architecture table.
- No threading, channel or UI changes.
- No over-engineering: three small private helpers (`color_text`, `parse_color`, `nibble`) and one error builder; no traits or generics.

## Findings

- none blocking.
- `src/store/profiles.rs` (`nibble`) — lower-case-only parse is deliberate and tested; fine. Nothing to change.

VERDICT: accept

KANBAN-DONE Q-04
