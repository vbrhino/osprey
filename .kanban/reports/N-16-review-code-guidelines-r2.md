# N-16 review — code-guidelines (r2)

Scope: r1 findings vs `bb454eb..57c806b` (`src/ui/explorer.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` (193 passed): green. No `#[allow(..)]`.

## r1 findings

- `:310-317` per-row `Node::Columns` + clone — fixed: `id_salt(("columns", database, schema, name))`, `Node` built inside the open-only closure.
- `:281-288` per-schema `Node::Objects` — fixed, same pattern (`("objects", database, schema, kind)`).
- `:225-230` per-database `Node::Schemas` — fixed (`("schemas", name)`).
- `:80-87, 163` per-frame `request(node.clone())` — fixed: `show_children` guards with `contains_key(&node)` before cloning; the failed-node retry moved to `retry_toggled`, whose node closure runs only on a toggle (egui 0.37 `CollapsingHeader` calls `header_response.mark_changed()` on toggle, so `changed()` holds).
- `:99-111` `apply` cloned before the check — fixed: `store` checks the borrowed node first, builds `Loaded` via `FnOnce` only when awaited.
- `:251` `show_starred(&mut self)` — fixed: `&self`.

## New defects from the fix

None.

VERDICT: accept

KANBAN-DONE N-16
