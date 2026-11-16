# Y-27 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (Recent/migration 9 sections), fmt/clippy/test all green.
Signatures of `RecentObject`, `Store::recent_objects`, `Store::touch_object` and migration 9 SQL match architecture.md exactly. No new modules beyond `store/recents.rs`; `store/mod.rs` adds only `pub mod recents`. No threading change (store calls on UI thread like favourites; DB thread untouched).

## Findings

1. src/ui/app/panels.rs:~203,~548 (`ScriptAs` → `request_script`/`show_script`) — "Script as" never touches the table. The card scope lists "a table or view opened (rows, New query, Script as, palette Enter)". Only three of the four paths touch. Fix: in `show_script`, on `Ok` with `ScriptSubject::Table { .. }` call `touch_recent` (the subject distinguishes routines, which are out of scope, so no kind leak into the action). Needs a test beside the three in tests/recents.rs. The ACs name only three paths, so this is a scope-vs-AC gap, but the scope line is explicit.

2. src/ui/app.rs:~669 — palette `SelectTop` now calls `sync_active_tab()` only to learn the profile id; this mutates `self.active` as a side effect that this arm did not do before (the `Definition` arm does the same, so it is consistent, but it is a behaviour change on the palette path). Low risk; use `self.tabs.active().profile_id` if you want the touch to be side-effect free. Taste, not a defect.

3. src/ui/app/panels.rs:~113,~138 — new fns lack the blank line between items used elsewhere in the file? (rustfmt passes; the file already packs methods tight.) Not a finding; ignore.

No over-engineering found: `RECENT_LIMIT`, `DAY_MS`, `age_text`, `show_recent_row` are each used once and small; `now_ms` is threaded via `TreeLook`/`TreeCtx`/`Frame` (3 hops) rather than read in the explorer, which keeps the explorer pure and testable — acceptable.

VERDICT: rework
KANBAN-DONE Y-27
