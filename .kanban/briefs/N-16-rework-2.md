# N-16 — Explorer: lazy object tree with favorites

You implement card N-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/explorer.rs` exactly as in `.kanban/architecture.md`. The pure part (`request`, `apply`,
`reset`, `select_top_sql`) is tested; `show` is drawing code (exempt).

## Constraints
- State: `HashMap<Node, Loaded>` with private `enum Loaded { Loading(u64), Ready(Vec<Item>), Failed(String) }`,
  `next_id: u64`, `filter: String`. Nothing else.
- `show` returns all actions of the frame in a `Vec`; it calls `request` for a node whose
  `egui::CollapsingHeader` is open and not loaded, and returns `Send(cmd)` for it. Use
  `CollapsingHeader::new(..).id_salt(node)` so equal names in different databases do not collide.
- No allocation per frame beyond the actions and labels egui needs; never format an item list per frame
  beyond the visible headers.
- Favorites shown under a database come from the `favorites` argument (`favorites.get(db)`); rows show a
  `★` before favorite table names.

## Pointers
- `src/db/catalog.rs` (`Node`, `Item`, `quote_ident`), `src/db/protocol.rs`, `src/store/favorites.rs`.
- egui: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/containers/collapsing_header.rs`, `Response::context_menu`,
  `ui.ctx().copy_text`.

## Boundaries
Only `src/ui/explorer.rs`.

## Acceptance criteria
- [ ] `request(node)` returns `Some(Command::Explore { request_id, node })` with a new id for a node neither loaded nor loading, `None` otherwise
- [ ] `apply` stores the items of an `Explored` whose `request_id` is the one pending for that node and returns true; a stale or unknown id returns false and changes nothing
- [ ] `ExploreFailed` marks the node failed (shown in red, retried by collapsing and expanding again: `request` allows a failed node)
- [ ] `reset` forgets every node and pending request
- [ ] tree: databases → `★ Favorites` (when the database has any) + schemas → `Tables`/`Views`/`Procedures`/`Functions` → objects → columns (tables and views only), each level requested on first expand
- [ ] the current database is drawn bold; a database's context menu has `Use database` (→ `Send(Command::UseDatabase)`)
- [ ] a table or view row: double-click → `InsertSql(select_top_sql(..))`; context menu `Select top 1000`, `Copy name` (`[schema].[name]` to the clipboard), `★ Favorite`/`Remove favorite` (→ `ToggleFavorite`)
- [ ] a filter box above the tree hides loaded objects whose name does not contain the filter (case-insensitive)
- [ ] `select_top_sql` quotes every part with `quote_ident`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# N-16 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/explorer.rs` (`pub mod explorer;` already in `ui/mod.rs`). Public surface matches `architecture.md` exactly (`ExplorerAction`, `Explorer::{new,reset,request,apply,show}`, `select_top_sql`). No new deps, traits or generics; no threading or channel code. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass.

## Findings

- `src/ui/explorer.rs:162-165` with `:80-89` — a failed node is asked for again **every frame while its header stays open**, not on collapse + expand. `show_children` runs every frame for an open node and calls `request`, which accepts `Failed`. So `Failed` turns back into `Loading`, another `Explore` goes out, the answer fails again, and the loop repeats at DB round-trip speed. Each event repaints the UI (`notify`), so the loop never stops. Why it matters:
  - It breaks the AC ("retried by collapsing and expanding again").
  - It breaks the performance rule "Explorer nodes load once on first expand".
  - The DB thread has one client and runs one command at a time (architecture §Threads), so the stream of `Explore`s queues in front of the user's `Execute`s.
  - The red error barely shows before it flips back to "loading…".
  - Fix: only re-request a failed node on a real expand transition. Either track open/closed (e.g. `CollapsingHeader::show(..).openness` / `body_returned`) and request only when a node becomes open, or clear `Failed` entries on collapse so the next expand requests again. Add a test that a `Failed` node does not re-request without a collapse.




### code-guidelines
# N-16 review — code-guidelines (r1)

Scope: `git diff build...HEAD` → `src/ui/explorer.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/explorer.rs:310-317` — `show_object` builds `Node::Columns` (3 `String`s) and clones it for `id_salt` (3 more) for **every visible table/view row, every frame**, open or collapsed. An open `Tables` branch with 2 000 tables costs ~12 000 `String` allocations per frame — the hot path the facet names. Fix: `id_salt(("columns", database, schema, name))` (borrowed tuple, as `show_schema` already does at :278) and build the `Node` inside the `.show` closure, which only runs when the header is open.
- `src/ui/explorer.rs:281-288` — same pattern per open schema: 4 × `Node::Objects` (2 `String`s each) plus a clone each, every frame. Same fix.
- `src/ui/explorer.rs:225-230` — same per database row: `Node::Schemas` built and cloned every frame, open or not. Same fix.
- `src/ui/explorer.rs:80-87, 163` — `request(node: Node)` takes ownership, so `show_children` clones the node every frame for every open node only to have `request` return `None` almost always. Take `&Node` and clone only on the insert path (the `Command::Explore` needs one owned copy, the map key another).
- `src/ui/explorer.rs:99-111` — `apply` clones `node` and the whole `items` vec before checking whether the answer is awaited; a stale answer is deep-copied and dropped. Check `matches!(self.loaded.get(node), Some(Loaded::Loading(p)) if *p == request_id)` on the borrowed fields first, then clone.
- `src/ui/explorer.rs:251` — `show_starred` takes `&mut self` but only calls `self.matches`; `&self` says what it does. (nit)





### test-coverage
# N-16 review — test-coverage (r1)

Checked: `git diff build...HEAD` (only `src/ui/explorer.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green; 6 explorer tests pass.

## Findings

- `src/ui/explorer.rs:433` — `contains_ignore_case` (filter AC) has no test. It is a hand-rolled char-by-char matcher, not a `to_lowercase().contains()`, so it is the code most likely to be wrong: match not at index 0 (`"Orders"` / `"der"`), case mix (`"ORDERS"` / `"orders"`), needle longer than haystack, partial prefix match followed by a later full match (`"aab"` / `"ab"`), non-ASCII (`"Ärger"` / `"ä"`). Swapping the `(Some(_), None) | (None, None)` arm for `(Some(_), None)` alone, or returning on the first mismatching start, passes every current test. Add a table test on `contains_ignore_case` (or on `Explorer::matches` with `filter` set, which also pins "empty filter matches all").
- `src/ui/explorer.rs:419` — `is_favorite` has no test. It decides `★` label and `★ Favorite` vs `Remove favorite` (→ which `ToggleFavorite` the user means). A bug comparing name only (ignoring schema) or ignoring database stars `sales.Orders` when only `dbo.Orders` is starred; nothing catches it. One test: same name, other schema → false; other database → false; exact → true.
- `src/ui/explorer.rs:505,571,600` — "`apply` stores the items" is never asserted: tests only check the `bool` and that `request` returns `None` afterwards. An `apply` that stores `Loaded::Ready(Vec::new())` or the items of the wrong event passes. Assert the stored items (the test module can read `explorer.loaded.get(&node)`), e.g. `Ready(items)` with `items == [Orders]`.
- `src/ui/explorer.rs:607` — reset test covers a *loaded* node only. "forgets every … pending request" is untested: a `reset` that drops `Ready` entries but keeps `Loading` passes. Add: request node → reset → `request(node)` is `Some` with a new id, and the pre-reset answer to that id returns false.
- `src/ui/explorer.rs:387` — the `Copy name` text (`[schema].[name]`, AC) is built inline inside the context-menu closure, so it cannot be tested; a `]` in schema/name is the same injection risk `select_top_sql` guards against. Extract a pure `qualified_name(schema, name)` (or reuse with `select_top_sql`) and test it with `a]b`.

## Not findings

- `request`/`apply` id and staleness edge cases (loading, loaded, failed retry with new id, unknown id, other node, non-explore event, stale failure leaving the node loading) are each pinned by a test that fails on the obvious bug.
- `select_top_sql` test covers bracketing and `]` doubling in all three parts.
- Tree shape, bold current DB, menus, double-click: drawing code, exempt.



