# Y-23 review — architecture (r1)

Scope: `git diff build...HEAD` — src/ui/explorer.rs, src/ui/app/panels.rs, src/ui/app/tests/panels.rs. No Cargo.toml, lib.rs or mod.rs change. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (1630 passed).

Findings:
- src/ui/app/panels.rs:~187 — `tab.title = title` and `editor.set_text/reveal` are set from the app instead of through a `Tabs` helper (other openers such as `open_table`/`open_index` go via `Tabs`). Placement only, no defect; one local use, so a new helper would be over-engineering. No action required.
- src/ui/explorer.rs `new_query_sql` is `pub` and imported by panels.rs — matches the existing `select_top_sql` pattern. No action.
- `ExplorerAction::NewQuery { database, schema: Option, table: Option }` matches the card signature; no extra abstractions, traits or generics. Threading rules hold: `Command::UseDatabase` goes through `send_to` (DB thread), no blocking in the UI, no new channels.
- Only the files the card names change; nothing outside scope.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE Y-23
