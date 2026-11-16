# Review brief Y-24 — facet: code-guidelines

You review ONE facet of card Y-24. You do not fix anything; you do not commit.

## The card
## Story

As a user of a database with many schemas and thousands of tables, I want the tree to load all objects of a database at once and the filter to search all its schemas, so that I find a table without opening its branch first.

## Scope

- `Node::Contents { database }` and `children_query` for it: every table, view, procedure and function with schema, kind and row count, one query
- the explorer builds schemas, kinds and counts from that one answer; `Node::Schemas` and `Node::Objects` are no longer asked by the tree
- filter over the whole database; schemas with hits open with their count; hit highlighted
- no `Databases` header row under a profile; databases are the first level
- row count as weak text right of a table name (E2)

## Out of scope

- the kind level itself (Y-25)
- columns in the per-database load (stay lazy)
- Redis/ES trees

## Acceptance criteria

- [ ] live test: `Node::Contents` on the test database returns every table, view, procedure and function of every schema with the right kind, and the row count of a table with 3 rows is 3; a view's count is empty
- [ ] test: one database expand sends exactly one catalog command; opening schemas and kinds after that sends none
- [ ] kittest: filter `pay` with tables `dbo.EmployeePayslip`, `pay.PayRun`, `hr.Absence` loaded: `dbo` and `pay` show with `(1)`, `hr` is not drawn, the hits are drawn with the match highlighted; clearing the filter restores the tree as it was
- [ ] kittest: a profile's tree starts with its databases, no `Databases` row
- [ ] kittest: a table row shows its row count as weak text at the right (`1.3M`, `48.2k`, `0`), a view none
- [ ] Y-21 still holds: favourite schemas first, `Other schemas (n)`, `Hidden (n)`; a hit in a hidden schema shows under `Hidden (n)`
- [ ] query text: one statement, metadata views only (`sys.objects`, `sys.schemas`, `sys.partitions` with `index_id < 2`), no `dm_` view, no `COUNT(*)` on a user table


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
