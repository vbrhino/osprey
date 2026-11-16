# Y-24 review — code-guidelines (r2)

Delta checked: `268576a..96acc03`. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow(..)]` left in `src/ui/explorer.rs` or `src/db`.

## r1 findings
1. `#[allow(clippy::too_many_arguments)]` — fixed: `Rows { All, Hits }` replaces `window`/`range`/`filtering`; `show_objects` has 6 params, `spans` lost its closure argument.
2. Dead `Node::Schemas`/`Objects` — kept, now documented as a one-level client (catalog.rs doc comments). Acceptable.
3. Worker failure duplication — fixed via `explore_failed`.
4. `show_contents` wrapper — removed; `Contents` carries `database`.
5. Indexed loop in `Contents::keep` — fixed (`iter_mut`).
6. `kind_index` duplicate order — unchanged; compile-checked exhaustiveness, fine.
7. `objects.clone()` per `Contents` event — unchanged; not a defect.

## New, minor
- src/ui/explorer.rs:~880 — the local closure `name_of` in `spans` shadows the pub fn `name_of` of the same module; rename (`object_name`) for readability. Taste.
- `Contents::database` duplicates the key of `Loaded` map entry; harmless, saves a wrapper.

No actionable defects.

VERDICT: accept

KANBAN-DONE Y-24
