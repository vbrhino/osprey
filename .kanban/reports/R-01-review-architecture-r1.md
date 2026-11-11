# R-01 review — architecture, round 1

Scope check: `git diff build...HEAD` touches only `src/ui/theme.rs` (card scope). No Cargo.toml, lib.rs or other module changes. No new abstractions, traits or generics; the one helper (`glyph_trace`) is test-only. No threading/channel impact.

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass.

Findings:
- none actionable.

Notes (no action required):
- `src/ui/theme.rs` `fonts()`: Phosphor now first in both families, body font second, egui defaults after: matches AC1.
- `each_icon_glyph_is_drawn_from_phosphor`: uses egui's own `characters()` map over `icons::ALL` for both families: matches AC2, no new dependency.
- `text_lays_out_in_the_body_font`: compares the shipped chain's layout of "Run" against a body-font-only chain: covers AC3 without a new dependency.

VERDICT: accept

KANBAN-DONE R-01
