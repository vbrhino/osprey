# Review brief N-18 — facet: code-guidelines

You review ONE facet of card N-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a panel listing my earlier queries on this database, newest first with favorites on top, searchable, so that I can load, re-run or star a query in one click.

## Scope

- `src/ui/history.rs`: `HistoryAction`, `HistoryPanel`, `preview`, `relative_time`, tests

## Out of scope

- loading entries (the app calls the store on context or filter change)

## Acceptance criteria

- [ ] `preview` collapses whitespace runs (newlines included) to one space, trims, and cuts at `max_chars` characters (not bytes) with `…`
- [ ] `relative_time`: < 1 min `just now`, < 1 h `N min ago`, < 24 h `N h ago`, < 7 d `N d ago`, else `YYYY-MM-DD` (UTC); a future time reads `just now`
- [ ] a filter box on top; editing it returns `FilterChanged` (the app reloads with `filter()`)
- [ ] each row: `★`/`☆` toggle (→ `SetFavorite`), the preview (hover: full SQL), run count and relative time; click → `Load(sql)`, double-click → `Run(sql)`, context menu `Delete` → `Delete(id)`
- [ ] an empty list says `No queries yet on this database`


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

# N-18 — review code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/history.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` pass. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/history.rs:136` (`show_row`) — `.on_hover_text(&row.entry.sql)` copies the full SQL of every row on every frame: in egui 0.37 `on_hover_text` takes `impl Into<WidgetText>` and converts eagerly (`response.rs:785`, `&String` → `RichText::new(String)`) before checking hover. SQL length is unbounded (whole scripts land in the history), so a list of N entries allocates and copies N full scripts per repaint while nothing is hovered — exactly the "needless `String` allocation on a hot path" this facet rules out. Fix: `.on_hover_ui(|ui| { ui.label(&row.entry.sql); })`, which only builds the text while the row is hovered. (Optional: keep the accessible description via `describe_for_accessibility` with the preview, not the full SQL.)
- `src/ui/history.rs:23` — the `///` "A minute, an hour, a day and a week in milliseconds." attaches to `MINUTE_MS` only; `HOUR_MS`, `DAY_MS`, `WEEK_MS` have none. Use a plain `//` group comment or one doc line each. Nit.
- `src/ui/history.rs:60-115` — `new()` plus a hand-written `Default` that calls it; both fields are `Default`, so `#[derive(Default)]` on `HistoryPanel` (and `new` → `Self::default()`, or drop `new`) is the idiomatic, shorter form. Nit.
- `src/ui/history.rs:158` (`preview`) — `split_whitespace().collect::<Vec<_>>().join(" ")` builds a `Vec` and an intermediate `String` before the `chars().take()` copy. Not a hot path (runs once per entry in `set_entries`), so no action required; noted only because a single pass pushing into one `String` with a char counter would do it without the two throwaway allocations.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
