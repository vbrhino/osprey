# Review brief Y-40 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-40 review — code-guidelines r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow]` added.

## Findings

- src/ui/grid.rs:~495 (show_grid cell arm) — the `is_canonical()` fast path is removed; every visible cell now runs `shown_text` → `compact_json` and `moment_text` each frame, and a multi-line JSON cell is fully `serde_json`-parsed and re-serialised every frame per visible cell. Card says formatting runs once per selected cell, never per frame; this is the hot path. Cache by cell id (as `value_view::cached`) or keep the canonical shortcut.
- src/ui/grid.rs:~636 `draw_cell_text` — `shown.to_owned()` / `format!` for `on_hover_text` is built eagerly for every cell every frame (old code borrowed `shown`). Use `on_hover_text` with a borrowed `&str` when no moment, or `on_hover_ui` so the allocation happens only on hover.
- src/ui/grid.rs:~497 — comment "no cell is rebuilt and no `Cow` stands between the arena and the label" is now false (`shown_text` returns `Cow`, may build a `String`). Rewrite to current truth.
- src/ui/value_view.rs:`Entry::holds` — memcmp of up to 1 MiB source against kept bytes on every frame, plus `cut` recomputed; cheap but is per-frame work on the 1 MiB case the perf criterion targets. Compare only on `source.len()` plus a cheap hash/ptr, or drop the byte compare.
- src/ui/value_view.rs:`show_json`/`line` — per frame per visible node: `key.clone()`/`format!` path, `number.to_string()`, `moment_text` (chrono Local format) for every number leaf. Only objects' children are uncapped (arrays capped at MAX_ARRAY_ITEMS); a 1 MiB object with 50k fields lays out 50k lines when open. Cap object fields too, or draw rows lazily.
- src/ui/value_view.rs:`Value::of` — `let mut json/moment = None` assigned from an `if let … else if let` chain; a `match` returning `(kind, json, moment)` removes the mutables (brief: match over if-let chains).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
