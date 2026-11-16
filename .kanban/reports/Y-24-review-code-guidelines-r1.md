# Y-24 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. The brief has no `## Standards` section; judged against its facet text (idiomatic Rust, no dead code, no `#[allow]`).

## Findings

1. src/ui/explorer.rs:740 — `#[allow(clippy::too_many_arguments)]` on `show_objects` (9 params) — the brief forbids silencing clippy. The cause: `window`, `range` and `filtering` encode one choice (all of a kind's objects, or its hits) in three arguments, and `show_kinds` computes a dummy `0..0` window when not filtering. Pass one value, e.g. `enum Rows { All(Range<u32>), Hits(Range<usize>) }`, or compute `index_of`/`rows` in `show_kinds`; drop the allow. **Real defect.**
2. src/db/catalog.rs:159-208, src/ui/explorer.rs:473-475, src/ui/conn_tree.rs:1302 — `Node::Schemas`/`Node::Objects` and their `children_query` branches are no longer produced by any production code (only tests/live.rs and unit tests); the explorer keeps an empty match arm for them. Dead in production; the card scope says "no longer asked" but does not say keep. Remove them with their tests, or leave a one-line justification (live tests of the old queries) — taste, not rework.
3. src/db/worker.rs:~528-568 — the `Contents` arm and the generic arm repeat the read / `forget_failed_reader` / `checked` failure sequence. Fold the failure path (`ExploreFailed` + `checked`) into one place. Minor.
4. src/ui/explorer.rs:481-492 — `show_contents` only unpacks `Node::Contents` (let-else with silent `return`) and forwards to `show_schemas`. `show_children` already knows the node; pass the database name directly or inline. Minor.
5. src/ui/explorer.rs:242-245 — `for at in 0..self.schemas.len()` indexing `self.schemas[at]` twice; destructure `Self { schemas, hits, .. }` and `for schema in schemas.iter_mut()`. Minor.
6. src/ui/explorer.rs:1201-1208 — `kind_index` duplicates the order of `KINDS` (and `ObjectKind`'s new `Ord`). Could be `KINDS.iter().position(..)`, or `kind as usize` if the enum is `repr`-ordered. Minor; compile-checked exhaustiveness is a fair reason to keep it.
7. src/ui/explorer.rs:333 — `objects.clone()` of the whole database list on every `Contents` event (thousands of objects), plus a second sort pass in `Contents::new`. `apply(&Event)` forces a borrow; acceptable once per database, but worth noting for the large-database case this card targets. Not a defect.

## Verdict
Only finding 1 is a defect against the brief.

VERDICT: rework

KANBAN-DONE Y-24
