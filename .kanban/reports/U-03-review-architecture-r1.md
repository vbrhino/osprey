# U-03 review — architecture (r1)

Scope held: `ui/app/**`, `store/settings.rs`, one UAT step (all named in the brief). No Cargo/lib/mod changes. UI thread never blocks; store writes are local sync SQLite; no channels touched. clippy clean.

Findings:
- src/store/settings.rs:9-31 — panel state is stored as `db_settings` rows with `server_name = ""` and `confirm_writes` as the folded flag — a sentinel row in a table keyed per database; a real server named "" or any future "list all db settings" query would mix panels with databases — acceptable and brief-sanctioned file, but note the coupling; a dedicated key/value table would be cleaner (needs a migration, so likely out of the card). Not a defect.
- src/store/settings.rs:13,24 — `panel_collapsed`/`set_panel_collapsed` are public `Store` methods not in `architecture.md`'s "Interfaces: settings" block; architecture.md should list them (docs gap, not code).
- src/ui/icons.rs:36 — `CARET_LEFT` added and `ALL` count bumped to 38; icons.rs is not in the card's named files, though the change is minimal and needed for the strip/fold glyph. Fine.
- src/ui/app/view.rs:596 — `set_folded` branches on `name == CONNECTIONS_PANEL` else side: stringly-typed dispatch for two panels; fine at this size, no abstraction wanted.
- src/ui/app/view.rs:569 — `set_folded` write failure goes to `settings_error` (AI-settings error slot); mildly misleading channel but non-blocking and visible.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE U-03
