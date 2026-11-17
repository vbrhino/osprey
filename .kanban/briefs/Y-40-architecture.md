# Review brief Y-40 — facet: architecture

You review ONE facet of card Y-40. You do not fix anything; you do not commit.

## The card
## Story

As a user reading a stored value (a Redis field, an ES field, a Pulsar payload), I want it shown in the shape it has, so that I read JSON as a tree, an epoch as a date and binary as hex.

## Scope

- `ui::value_view`: takes bytes or text and draws: JSON (object/array that parses) as a collapsible tree with coloured keys/strings/numbers; a whole number between 1e12 and 4e12 (or 1e9..4e9) with its local date-time weak beside it; non-UTF-8 as a hex dump (offset, 16 bytes, ASCII); else wrapped text
- a size cap: above 1 MiB only the first MiB is parsed/drawn, with a note
- a value pane: right of the grid in Redis key tabs, shows the selected cell through `value_view`, with its kind and size and `Copy`; the pane is foldable and its width is stored in `app_settings`
- the grid shows a detected JSON cell as compact one-line JSON and an epoch cell with its date as weak suffix (RX2)
- formatting runs once per selected cell, never per frame (cache by cell id)

## Out of scope

- ES and Pulsar use it in their own cards (Y-45, Y-35)
- editing values

## Acceptance criteria

- [ ] test: `{"user":7,"since":1763290000000}` classifies as JSON; `since` gets a date suffix; `7` does not
- [ ] test: bytes `00 ff 10` classify as binary and render a hex line `00000000  00 ff 10` with `...` in the ASCII column
- [ ] test: a 3 MiB JSON string parses only its first MiB and says so
- [ ] kittest: selecting the `city` cell of `shop:customer:1` shows `Antwerpen` in the pane with `text · 9 B`
- [ ] perf: drawing a selected 1 MiB JSON value costs no parse per frame (a counter in the test shows one parse over 10 frames)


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

# Y-40 review — architecture (r1)

fmt, clippy, tests: clean.

- src/ui/grid.rs:162-170, 497-510 — `shown_text` runs `compact_json` and `moment_text` on every visible cell every frame. A multi-line JSON cell is fully parsed and re-serialised per frame (cell text can be up to 1 MiB); every in-range numeric cell parses an i64 and allocates a formatted date per frame. The old `is_canonical` fast path (no Cow, no work) is gone, so all cells pay now. Breaks the card ("formatting runs once ... never per frame") and the architecture Performance rules ("UI never formats a cell", "no per-cell heap allocation on the hot path"). Fix: classify in the DB-thread/arena step, or cache per (result set, row, col) / per column once per result set; restore the canonical fast path for plain cells.
- src/ui/value_view.rs:131-139 — `cached` stores every ever-selected cell's `Value` (a copy of up to 1 MiB plus the parsed tree) in egui temp data under a per-cell id; nothing evicts. Browsing cells grows memory without bound. Fix: keep only the last-shown entry (single slot per pane, keyed by cell id), which also matches the "once per selected cell" intent.
- src/ui/value_view.rs:236-251 — `show_json` caps arrays at `MAX_ARRAY_ITEMS` but not objects; an object with 100k keys under 1 MiB lays out all of them each frame with a `format!` per key. Same cap (or row virtualisation) needed.
- src/ui/value_view.rs:73-92 — `Kind::Hex` is unreachable from the only caller: grid cells are `&str`, so `from_utf8` never fails there. Public hex path is exercised only by tests until Y-45/Y-35; acceptable, but the pane never shows binary for Redis as the story says.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
