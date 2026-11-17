# Y-45 review — code-guidelines, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]` in the diff.

Findings (minor, none blocking):

- src/ui/doc_view.rs:~226 (`table`) — `shaped(value.clone())` clones every cell of every row, though `items` is owned and could be consumed (`into_iter`, `remove`/`take` per key). Cost is once per hit via the cache, so low impact.
- src/ui/doc_view.rs:~218 (`table`) — `item.as_object().into_iter().flatten().map(|(name, _)| name)` is `item.as_object().into_iter().flat_map(Map::keys)`; shorter and clearer.
- src/ui/doc_view.rs:~290 (`show_fields`) — per frame per field a `String` is built for `at` (`entry.name.clone()` or `format!`), plus `format!` for labels. Small, but this is the per-frame path; `id_salt` could take a tuple/`Id::with` chain instead of a joined path string.
- src/ui/doc_view.rs:~186 (`insert`) — when a leaf and a deeper path share a name (`a` and `a.b`), the `Some(entry)` arm silently drops the value if the existing entry is not a `Group`. Cannot arise from a normal ES mapping, but the drop is silent; `push` overwrites in the other direction, so the two arms disagree.
- src/ui/doc_view.rs:~48 (`Document::of`) — two consecutive `if … { continue }` guards on `id_of` and `META_COLUMNS`; one `||` condition reads simpler.
- src/ui/doc_view.rs:~208 (`shaped`) — guard order `all(is_object) && !is_empty()`: test `!is_empty()` first, so the empty case does not rely on `all` being vacuously true.

VERDICT: accept

KANBAN-DONE Y-45
