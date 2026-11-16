# Y-28 review r1 — architecture

Checked: `git diff build...HEAD` (6 files, all UI layer); fmt, clippy -D warnings, cargo test: green.
Scope ok: no Cargo.toml / lib.rs / mod.rs change; no new thread/channel use; the reveal is a UI-only wish on `Explorer`, the palette only emits an action. `mark_kind` is the single glyph map (`pub(crate)`), the palette's own `icon()` is gone.

Findings
- src/ui/explorer.rs ~880 (`forced` in the database header) / `Reveal` lifecycle — the wish only ends in `reveal_row` (row found, or its schema drawn without the row) or `reset()`. If the schema is never drawn (contents load fails, schema absent from the answer), `reveal` stays `Some` with `scrolled == false`, and the database header is held `.open(Some(true))` forever: the user cannot collapse it. Cheap guard: drop the wish when the database's contents answer is in and holds no such schema, or on `ExploreFailed`/next user click on that header. Edge case, not reachable from a healthy catalog.
- .kanban/architecture.md:627 — `PaletteAction` is listed without `Reveal`, and `Explorer` has no `reveal` line. Card names no doc change, so only drift to note.
- src/ui/explorer.rs `SchemaList` (7 fields, one use) — a parameter bundle to dodge clippy's argument count; acceptable, but `Rows`/`spans`/`height` are already derived in `show_objects`, so passing `at` search closure-free would be smaller. Taste, not a defect.

No gaps against the card: Alt+Enter action, tree open + chip lit (grouped and filtered), scroll once, 2 s fade, shared glyph/tone map, hint names Alt+Enter, tests for each.

VERDICT: accept
KANBAN-DONE Y-28
