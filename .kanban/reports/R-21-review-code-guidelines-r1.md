# R-21 review — code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code, `show_node` now borrows `&KeyNode` (clones only on click/push).

Findings (minor, not defects):

- src/ui/key_tree.rs:~271 (`frame.listed.insert(prefix.to_owned(), nodes)`) — a `String` allocation per listed level per frame, on the hot path this card optimises — the remove/insert dance exists only to satisfy the borrow; could be avoided by `Option::take`-style slot or `HashMap::get_mut` + `mem::take` of the Vec (keeps the key in place).
- src/ui/key_tree.rs:~379 (`frame.open.insert(prefix.clone())`) — clones the prefix every frame for every open folder even when already present; use `if !frame.open.contains(prefix) { insert }`.
- src/ui/key_tree.rs:~241 (`self.listed.clear()` in `store`) — drops the cache of every prefix on any answer, including a `ScanFailed` or an answer for an unrelated prefix; correct, just coarser than "refreshed per prefix". Acceptable.

VERDICT: accept

KANBAN-DONE R-21
