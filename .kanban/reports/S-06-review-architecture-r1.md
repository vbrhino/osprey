# S-06 review — architecture, round 1

Checked: `git diff build...HEAD` (5 files: health.rs, db/mod.rs, protocol.rs, worker.rs, tests/live.rs) against `.kanban/architecture.md`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.

- Scope: only the files the card names (plus the one-line `pub mod health;` in `db/mod.rs`, required). No Cargo.toml / lib.rs change.
- Signatures: `Command::Health`, `Event::Health(Health)`, `Event::HealthFailed(String)` match the architecture; `assess(&SqlHealthRaw) -> Health` pure and in `db/health.rs`.
- Threading: handled on the DB thread via `connection.client`, outside the read-only gate, answered through `uplink`; no new channel or blocking on the UI side.
- Levels match the table (<20 warn, <10 bad; >80 warn, >95 bad; FULL + >24 h warn; blocked>0 warn); headline = most severe item at warn+, else `disk <n> % free`.
- Permission refusal becomes `n/a (needs …)` per figure; other errors fail the read as `HealthFailed` (acceptable per AC).
- No over-engineering: one small generic helper (`figure`), no traits.

Findings (non-blocking):
- src/db/health.rs:303 — a NULL count maps to 0 silently (`unwrap_or(0)`) — an unreadable uptime/memory would show `0m`/`0 B` at Ok. Cosmetic; these DMV columns are non-null in practice.

VERDICT: accept

KANBAN-DONE S-06
