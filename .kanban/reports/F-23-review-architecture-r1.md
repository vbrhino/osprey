# F-23 review — architecture (r1)

Scope: `git diff build...HEAD` (3bdf560). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green.

## Findings

- `src/ui/schema_compare.rs:118` (`file` → `refresh`) and `:151` (checkbox → `refresh`), `:178` — `compare()` of both
  whole schemas, including the LCS line diff of every differing object, runs inside the egui frame. That breaks
  "never block the UI" (architecture.md:3). The card budgets this work at up to 5 s. The in-repo benchmark
  (5 000 procs × 40 lines) already takes ~80 ms release / ~550 ms debug per frame. Real schemas with long procs
  (each LCS can be up to 4 M cells, `MATCH_LIMIT`) freeze the window for seconds, and that happens again on every
  "Ignore whitespace" toggle. Precedent in this repo: sort, filter, aggregate and export go through
  `std::thread::spawn` + an `mpsc` answer + `request_repaint` (`src/ui/app/sort.rs:92`, `filter.rs:265`,
  `aggregate.rs:91`). Fix: run `compare` off the UI thread the same way, tagged with a generation so that a stale
  answer is dropped. An alternative is a cheap "differs?" pass eagerly, with the line diff only for the selected
  object.
- `src/model/schema_diff.rs:69-86` — the full `Vec<DiffLine>` is built for every differing, left-only and right-only
  object, even though only the selected one is drawn. This duplicates the text of the whole schema in memory, on top
  of the two `Vec<SchemaObject>` it already holds. Fixing the item above by diffing lazily removes this too.
- `src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/session.rs`, `tests/live.rs` — these files are outside the brief's
  boundaries (`schema_diff.rs`, `db/catalog.rs`, `src/ui/` view, `src/ui/app/**`). Also, `architecture.md` lists **no**
  F-23 signatures, although the card log says "interface fixed in architecture.md". The additions
  (`Command::ReadSchema`, `Event::Schema{,Failed}`, `SchemaObject`, `schema_query`, `schema`, the
  `ui::schema_compare` types) are the minimum the DB-thread rule requires, and they follow the existing
  `Definition`/`SearchHits` pattern. This is not a defect of the implementation. The overseer should still write
  these signatures into `architecture.md`, so that the design stays the binding source.
- `src/ui/schema_compare.rs:67` — `pub open` is never read outside the module. Make it private, like the other fields.
- `src/ui/schema_compare.rs:10,16,19` — `TITLE`, `IGNORE_WHITESPACE` and `NO_DIFFERENCES` are `pub(crate)` but used
  only inside the module. Only `COMPARE` is used by the tests. Drop the visibility on the other three.

Threading otherwise holds: the reads go to each link's DB thread over its `std::sync::mpsc` channel (`send_to`). They
use the isolated metadata reader (`reader` / `forget_failed_reader`). Request ids drop stale answers. No new traits,
generics or dependencies.

VERDICT: rework
KANBAN-DONE F-23
