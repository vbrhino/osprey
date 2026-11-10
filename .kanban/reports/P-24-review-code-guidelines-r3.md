# P-24 review — code-guidelines (r3)

fmt and clippy clean; no `#[allow]`.

## r2 findings

1. Chunk clone for the count — still fixed. `add_rows` no longer returns a count; the app counts `rows.row_count()` before the chunk moves.
2. Tab identity — NOT fixed, and the replacement adds a defect.
   - src/ui/app.rs:728 — `ShownTab` is still `ptr::from_ref(tab).addr()`, now with the tab count instead of the title. This is a heuristic, not an identity:
     - Closing a tab before the active one moves the survivor's address and changes the count, so its tab/widths/cell/script reset.
     - Close + add of another tab keeps the count and can reuse an address, so state carries over to the wrong tab.
   - src/ui/app/view.rs:54 — new: `self.tabs.saved().len()` runs every frame in `show_tab_results`. `saved()` builds a `Vec<SavedTab>` with a clone of every title and every SQL buffer. That is a full copy of all editor text per frame, only to read a length. It is worse than the per-frame title clone it replaces. Use `Tabs::len()` at the least.
   - Fix (asked for in r1 and r2): a `u64` id on `Tab`, issued by `Tabs`, compared instead.
3. `&mut Tab` helpers — unchanged from r2, not blocking.
4. `streaming` — fixed.
5. Duplicate run guard — fixed.
6. `result_slots` per-frame allocation — unchanged, not blocking.

## Verdict

VERDICT: rework

KANBAN-DONE P-24
