# Q-15 review — code-guidelines (r1)

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 787 passed. No `#[allow]` in `src`.

## Findings

- src/ui/app/connection.rs:75 (`with_link`) — the `&mut Self` it hands to the closure is never used: all 8 callers write `|_, link|` (app.rs:362, 368, 432, 458, 491; connection.rs:154, 203; run.rs:292). The helper does `links.remove(index)` + `insert(index, link)`: O(n) shifts, and for the length of the closure the link is missing from `self.links`, so any nested `self.link(id)` returns None. A panic inside the closure also drops the link. Replace with `self.link_mut(profile_id).map(|link| ..)`. The `link_index` and `with_link` helpers exist only for this. Dead parameter + needless risk.
- src/ui/app/ai.rs:114 — `objects_of(..).to_vec()` clones the whole catalog of the active database (plus `context.clone()`) on every AI request, only to end the borrow of `self.active_link()` before `self.tabs.active()`. `links` and `tabs` are disjoint fields: borrow `self.links` through `cached_objects(self.active, &self.links)` (as `show_editor` already does) and keep the `&[CatalogObject]`. Needless allocation of a large Vec.
- src/ui/app/panels.rs:47, src/ui/app/run.rs:413, src/ui/app/run.rs:501 — `session.context.clone()` (a `DbKey`) just to call `&self` methods / `store.record_query(&key, ..)` / read `server_name`. Immutable borrows of `self.links` and `self.store` coexist; borrow instead of clone (`show_confirm_writes_of` only needs `&context.server_name`).
- src/ui/app.rs:534 — `begin_set` takes `&[ColumnMeta]` and `to_vec()`s it, because `apply_event` matched `ref columns` and still hands `event` to `session.apply` afterwards. One extra column-vec clone per result set; moving it out would need the session to be applied first or the arm to clone only for the session. Low; acceptable if the session needs the event, but note it.
- src/ui/app/connection.rs:60 — `active_profile_id(&mut self)` is a getter whose real job is to refresh the `active` mirror; `show_search` (app.rs) and `show_editor` (panels.rs) call it and discard the result (`self.active_profile_id();`). Hidden mutation behind a getter-like name, and `active_link()` silently reads stale state if a caller forgets. Rename (e.g. `sync_active`) or compute from `self.tabs.active().profile_id` directly where `&self` suffices. Taste-level, but it is the main trap in the new design.
- src/ui/app.rs `apply_event` — a `match` where 12 of 15 arms end in `return;` and the rest fall through to a trailing `session.apply(event)`. Reads as an inverted control flow; a `bool`/early-return split (arms that consume the event vs. arms that also feed the session) would be clearer. Style only.

## Verdict

No defect in correctness or clippy discipline; the findings are idiom/allocation issues (the `with_link` shape and the catalog clone are the ones worth fixing).

VERDICT: accept

KANBAN-DONE Q-15
