# N-16 review — code-guidelines (r1)

Scope: `git diff build...HEAD` → `src/ui/explorer.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/explorer.rs:310-317` — `show_object` builds `Node::Columns` (3 `String`s) and clones it for `id_salt` (3 more) for **every visible table/view row, every frame**, open or collapsed. An open `Tables` branch with 2 000 tables costs ~12 000 `String` allocations per frame — the hot path the facet names. Fix: `id_salt(("columns", database, schema, name))` (borrowed tuple, as `show_schema` already does at :278) and build the `Node` inside the `.show` closure, which only runs when the header is open.
- `src/ui/explorer.rs:281-288` — same pattern per open schema: 4 × `Node::Objects` (2 `String`s each) plus a clone each, every frame. Same fix.
- `src/ui/explorer.rs:225-230` — same per database row: `Node::Schemas` built and cloned every frame, open or not. Same fix.
- `src/ui/explorer.rs:80-87, 163` — `request(node: Node)` takes ownership, so `show_children` clones the node every frame for every open node only to have `request` return `None` almost always. Take `&Node` and clone only on the insert path (the `Command::Explore` needs one owned copy, the map key another).
- `src/ui/explorer.rs:99-111` — `apply` clones `node` and the whole `items` vec before checking whether the answer is awaited; a stale answer is deep-copied and dropped. Check `matches!(self.loaded.get(node), Some(Loaded::Loading(p)) if *p == request_id)` on the borrowed fields first, then clone.
- `src/ui/explorer.rs:251` — `show_starred` takes `&mut self` but only calls `self.matches`; `&self` says what it does. (nit)

VERDICT: rework

KANBAN-DONE N-16
