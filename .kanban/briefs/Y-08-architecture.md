# Review brief Y-08 — facet: architecture

You review ONE facet of card Y-08. You do not fix anything; you do not commit.

## The card
## Story

As a user searching an index, I want to see where each hit matched, so that results I cannot explain make sense.

## Scope

- highlight in the search request
- highlight parsed per hit
- match column with the fragment
- matched cells accented

## Out of scope

- changing which documents match
- console tab
- SQL and Redis

## Acceptance criteria

- [ ] test: a search body with text carries the highlight block; without text it has none
- [ ] test: reply parsing keeps field and fragment per hit, markers mapped to ranges
- [ ] live ES: a document matching only in a field not shown by default gets a match column naming that field
- [ ] live ES: a term matching after the first line of a value is shown in the match fragment
- [ ] kittest: matched cells are drawn with the accent background; no markers appear in any cell


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-08 review — architecture (r1)

Scope judged: `git diff build...HEAD` (6489849, d2b562d, ddca29b). Files touched match the card's boundaries
(`es/index_query.rs`, `es/reply.rs`, `ui/grid.rs`, `tests/live_es.rs`); no `Cargo.toml`/`mod.rs`/`lib.rs`
change; no new `pub` item (all new items `pub(crate)`); parsing of highlights runs in `shape` on the ES
worker thread, no new channels or blocking in the UI. `cargo fmt --check` and clippy clean; `cargo test -q`
1541 passed, 1 failed (`ai::runner::tests::output_resets_the_idle_timeout`, timing test outside this card).

## Findings

- `src/es/reply.rs:183` (+ `src/ui/grid.rs:651`, `:884`) — the `\u{1}`/`\u{2}` markers are stored as data
  in the `ResultSet` and stripped ad hoc only in the grid's Ctrl+C / TSV paths. Every other consumer of the
  set gets them raw at HEAD: Copy as (IN-list, INSERT, Markdown, JSON via `App::copy_set_as` →
  `model::copy_as`, `src/ui/app/export.rs:201`), file export (`model::export`), and the cell viewer
  (`src/ui/app/export.rs:260`). — Invisible control characters land in the clipboard, in exported files
  and in the viewer, which the card forbids ("markers never shown"). The fix also needs one owner: put a
  single strip helper next to `MATCH_START`/`MATCH_END` and apply it wherever a `MATCH_TYPE` cell leaves the
  grid (copy_as, export, viewer, grid copy), instead of one private copy per call site (an uncommitted
  edit in the worktree already adds a third copy in `export.rs` for the viewer only).
- `src/ui/grid.rs:421` and `:600` — `matched_columns` and `show_match` each call `match_lines` for every
  visible row every frame (fresh `String`/`Vec` per line, `format!` of each line, linear column-name search
  per field). — Breaks the rule "the UI never formats a cell"; cheap at ~30 visible rows but it is parsing
  work that `shape` on the worker could do once. Low priority; acceptable if kept, but do not grow it.
- `src/ui/grid.rs:7` — the engine-neutral grid (shared by SQL, Redis, ES) now imports `es::reply` and
  switches behaviour on the magic type name `"es_highlight"`. — Couples the generic grid to one engine.
  Minor; if the constants and `match_lines` moved to `model::result` (a column kind for marked text) the
  grid would stay engine-agnostic. Not a rework reason on its own.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
