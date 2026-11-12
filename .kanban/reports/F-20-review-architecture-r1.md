# F-20 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green. No Cargo.toml / lib.rs / mod.rs change. Threading rules hold (DB thread owns the client, `std::sync::mpsc`, UI sends one `Search` per database and never blocks).

Note: `architecture.md` lists no F-20 signatures, so there is nothing to diff against. The new public items (`MatchIn`, `SearchHit`, `search_query`, `search`, `Command::Search`, `Event::Search*`, `Editor::reveal`, `Explorer::databases`, palette methods) are all needed. Edits outside the brief's boundaries (`protocol.rs`, `worker.rs`, `editor.rs`, `explorer.rs`, `session.rs`) are unavoidable for a new command and for "open at the match".

## Findings

1. src/ui/app.rs:972-988, src/ui/palette.rs:126-131 — a search keeps running when the palette closes without Esc (Enter/click `OpenHit`) or is reopened (Ctrl+P / Ctrl+Shift+F: `Palette::open()` sets `everywhere = None`, no `CancelSearch`). `App::everywhere` stays `Some`, so the remaining databases are still scanned (LIKE over every `sql_modules.definition`) on a shared server, with the results thrown away. Violates "cancel stops the rest". Fix: `OpenHit` calls `cancel_everywhere()`; `Search` start cancels/replaces cleanly; emit `CancelSearch` whenever the palette leaves everywhere mode while `searching`.
2. src/ui/app.rs:980-987 — `OpenHit` uses `sync_active_tab()` for the profile, but the hit came from `Run.profile_id`. After switching connection tab mid-search the definition is requested on the wrong connection (wrong server, or "not found"). Fix: carry/keep the run's profile id with the hits (or cancel the search on tab switch).
3. src/ui/app/everywhere.rs:21-27 — `all_databases` silently falls back to the current database when the explorer has not listed databases yet; the user sees a single-database search under an ticked "All databases". Minor: show it or load the list first.
4. src/ui/palette.rs:262 / `Everywhere.hits` — `hits` grows unbounded; only the display is capped at `HIT_LIMIT`. A broad term across all databases holds every hit in memory and silently hides everything past 200 with no "more" indicator. Cap the stored vec or show the count.

VERDICT: rework

KANBAN-DONE F-20
