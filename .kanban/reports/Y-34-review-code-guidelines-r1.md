# Y-34 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` are green. No `#[allow]` in the diff.

## Findings

- src/ui/topic_tree.rs:421-423 — `push_note` shows `no subscriptions` for an open tenant or namespace whose `Children` list is empty. Wrong text for a tenant with no namespaces or a namespace with no topics. The match arm is shared by every level, so the constant is misapplied. Pass the empty-text per level, or use a neutral "empty".
- src/ui/topic_tree.rs:176 — `show` clones `self.filter` into `before` on every frame, which allocates in the draw hot path. Use `TextEdit`'s `Response::changed()` instead.
- src/ui/topic_tree.rs:134-142 — `apply` clones the whole `Vec<Item>` and re-sorts it. `tree::children` already returns sorted items (src/pulsar/tree.rs, `items.sort_by`), so the sort is redundant. With 2 000 topics that is a clone and sort per answer for nothing. Drop the sort; the clone remains only because `apply` takes `&Event`.
- src/ui/topic_tree.rs:~211-224 vs `request` (~108-120) — `expand` and `request` repeat the same "skip when Loading/Ready, else mint an id, insert Loading, return List" block. Extract one helper (`ask(node)`).
- src/ui/tree.rs:177-183 — `topics_mut` is used only by a test, so it is dead in non-test code. Remove it or use it. Check whether `keys_mut` and `indices_mut` have non-test callers; if not, they follow the same pattern.
- src/pulsar/tree.rs:84-91 — `children` builds `format!("{tenant}/")` once per namespace inside the map closure. Hoist the prefix out of the loop.
- src/pulsar/tree.rs:99-122 — the dedupe `items.iter().any(|held| held.name == name)` is O(n²) over a namespace of thousands of topics (the card's 2 000 case). The `partitioned.iter().any(..)` lookup is also linear. Use a `HashSet` for both. `without_scheme` allocates a `String` per topic; return `&str` (`Cow`-free) instead.
- src/pulsar/tree.rs:~126-129 — `let items = match ..; let mut items = items;` is a needless rebinding. Write `let mut items = match ..`.
- src/pulsar/worker.rs (`list`) — `partitions` is parsed from `metadata["partitions"]` here, and again in `tree::detail`. Parse once, or have `detail` take the count.
- src/ui/topic_tree.rs `show_row` — `full` (`row.node.key()`, a `String` allocation) is rebuilt for each drawn row each frame; for subscription and note rows it clones `row.name`. Use `Cow` or build it only for the hover and menu.
- src/ui/topic_tree.rs `build_rows` — per rebuild it clones every name and detail into `Row`s. Acceptable when the rows are rebuilt only when stale, but a filter keystroke over 2 000 topics reallocates them all. Nice-to-have: store indices or borrowed `&str`.

## Verdict

None of these breaks behaviour except the first (wrong text on an empty tenant or namespace), and that one is cosmetic. The rest is idiom and hot-path allocation.

VERDICT: accept

KANBAN-DONE Y-34
