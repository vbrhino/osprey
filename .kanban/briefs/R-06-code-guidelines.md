# Review brief R-06 — facet: code-guidelines

You review ONE facet of card R-06. You do not fix anything; you do not commit.

## The card
## Story

As a screen-reader user and as a UI test, I want every icon-only button to have a name, so that it can be found and understood.

## Scope

- `src/ui/theme.rs`: `icon_button`
- every icon-only button in `src/ui` uses it (tabs close, filter chip close, result tab close, pin, settings, star toggles, …)

## Out of scope

- buttons that already show text
- visual changes

## Acceptance criteria

- [ ] `icon_button(ui, icon, name)` shows only the glyph, sets the accessible label to `name` (`Response::widget_info`) and `name` as hover text
- [ ] names: close tab `Close tab`, close result `Close result`, filter chip mark `Remove filter`, pin `Pin result`, settings `Settings`; others: a short verb phrase
- [ ] a test walks the AccessKit tree of the app (egui_kittest harness on `App::with_env` with a tab showing a result set) and finds no `Button` whose label is only private-use characters (U+E000–U+F8FF)
- [ ] `Settings` is found by `get_by_label("Settings")` and opens the settings window


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
