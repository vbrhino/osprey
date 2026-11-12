# T-05 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean.

## Findings

- src/ui/app/view.rs:227 (+ src/ui/tree.rs:70, src/ui/explorer.rs:160) — the connection bar now calls `link.tree.databases()` every frame. It builds a fresh `Vec<String>` and clones every database name each time. The old code borrowed `&[String]` from `App.databases`. This is a needless allocation on the per-frame path. Fix: have `Explorer::databases` and `Tree::databases` return `impl Iterator<Item = &str>` or `Vec<&str>`, and let `database_picker` take that. `everywhere.rs` would then collect only where it needs owned values. Taste-level, not blocking.
- src/ui/app/panels.rs:134-137 — the read-only lookup `kind_of(&self)` goes through `link_mut` and `keys_mut`, because `Tree` has no `&self` accessor for the key tree. It takes a `&mut` borrow for a read. Fix: add `Tree::keys(&self)`, or put `kind_of` on `Tree`. Minor.
- src/ui/app/connection.rs:22-23 — `use crate::ui::tree::Tree;` and `use crate::ui::tree::TreeAsk;` are on separate lines. Merge them into `use crate::ui::tree::{Tree, TreeAsk};`. Nit.
- src/ui/key_tree.rs:171-182 — `kind_of` scans every loaded prefix and takes the first hit in `BTreeMap` order. The old `key_kinds` map kept the last write. A key listed under two scans therefore resolves differently, but the kind is the same, so it is harmless. The per-click linear scan is acceptable.

## Checked, no issue

- No dead code is left: `note_key_kinds`, the `Item` import and the removed `TreeAction` variants are all gone.
- No `#[allow]` was added.
- The `match` in `Tree::show` and in `apply_tree_action` is idiomatic.

VERDICT: accept
KANBAN-DONE T-05
