# P-24 review — code-guidelines (r2)

fmt and clippy clean; no `#[allow]`.

## r1 findings

1. Chunk clone for the count — fixed. `add_rows` returns the rows taken and the app adds them to the session; a stale or dropped chunk returns 0.
2. Tab identity — NOT fixed. `ShownTab` is still `ptr::from_ref(tab).addr()` plus the title.
   - Closing a tab before the active one moves the surviving tab's address, so its tab/widths/cell/script reset.
   - Close + add can give a new tab the same address and the same `Query N` title (`default_title` takes the lowest free N), so it inherits the old state.
   - New: `shown_tab` clones the title `String` every frame (`show_tab_results`) and on every `Plan` event.
   - Fix: a `u64` id on `Tab`, issued by `Tabs`, compared instead.
3. `&mut Tab` helpers — partly fixed. `set_of`, `slot_index` and `slot_count` take `&Tab` and the `Plan` arm is documented. Read-only paths (`show_status`, `query_status`, `show_result_menus`, `copy_set`) still need `&mut self` because `Tabs::active`/`running` return `&mut`. Not blocking.
4. `streaming` — fixed (`.filter`).
5. Duplicate run guard — fixed (`refused_while_running`).
6. `result_slots` per-frame allocation — unchanged, low priority, not blocking.

## Verdict

VERDICT: rework

KANBAN-DONE P-24
