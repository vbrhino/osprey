# F-23 review — architecture (r2)

Scope: `git diff build...HEAD` (ebb18e7). `cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` are green.

## r1 findings

- UI blocks on compare — **fixed**. `SchemaCompare::work` (`src/ui/schema_compare.rs`) runs `compare` on a
  `std::thread` over `Arc` snapshots and answers through `std::sync::mpsc` plus `request_repaint`, the same pattern
  as sort, filter and aggregate. Replacing `working` drops a stale answer. A changed side or a whitespace toggle only
  sets `stale`. The status line says "Comparing…" in the meantime.
- Diffs built for every object — **fixed**. `Difference` holds indices, and `Difference::lines` diffs only the clicked
  object. `same_text` decides "differs?" without building a diff, and it agrees with `lines_of` on blank and
  whitespace-only lines.
- `pub open`, and `TITLE`, `IGNORE_WHITESPACE` and `NO_DIFFERENCES` at `pub(crate)` — **fixed** (now private).
- Signatures missing from architecture.md, and `protocol.rs`/`worker.rs`/`session.rs` outside the brief's file list —
  unchanged. This is for the overseer, not the implementer: record `Command::ReadSchema`, `Event::Schema{,Failed}`,
  `catalog::{SchemaObject, schema_query, schema}`, `model::schema_diff::{Change, DiffLine, Difference, compare}` and
  `ui::schema_compare::{SchemaCompare, Connection, Ask}` in `architecture.md`.

## Findings

- `src/ui/schema_compare.rs` (`draw_found`, click handler) — the line diff of the clicked object still runs inside the
  frame. `MATCH_LIMIT` bounds it to one LCS of at most 4 M `u32` cells per click, a one-off hitch of tens of
  milliseconds. This is acceptable now. If such hitches show up, it can be moved onto the same worker thread as the
  compare later. It is not a defect.

VERDICT: accept
KANBAN-DONE F-23
