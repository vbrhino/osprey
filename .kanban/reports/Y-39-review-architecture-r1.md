# Y-39 review — architecture, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass.
Scope: only `src/kv`, `src/engine/event.rs`, `src/ui/{key_header,tabs,session,mod}.rs`, `src/ui/app/{events,view}.rs` and tests changed; no `Cargo.toml`/`lib.rs` change. Threading holds: the DB thread builds the header, a single `Event::KeyHeader` (std mpsc) carries it, the UI only reads `KeyTab.header`.

- src/ui/key_header.rs:82-87 — `if unit == "B" { format!("{length} B") } else { format!("{length} {unit}") }` yields the same string in both branches — dead branch; drop it. Minor.
- src/ui/key_header.rs:73,135 — `length_text` and `kind_mark` each match on the lowercased kind separately; the worker also lowercases (`read_page`). Three places know the type names. Acceptable, not a defect.
- src/kv/worker.rs:~700 — the count is re-asked on later pages (`length_command`) outside the header pipeline: intended per the comment, matches "one pipeline per open/refresh". No finding.
- src/ui/tabs.rs:539 — Refresh resets `header` to None, so the row disappears until the new read answers (one-frame flicker). Taste, not a defect.

No over-engineering found: one struct, one enum, one event, one pure UI module.

VERDICT: accept

KANBAN-DONE Y-39
