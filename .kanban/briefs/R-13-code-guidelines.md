# Review brief R-13 — facet: code-guidelines

You review ONE facet of card R-13. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to type requests as in Kibana Dev Tools, so that what I know works in the app.

## Scope

- new `src/es/mod.rs` (`pub mod console;`), `src/es/console.rs`, `pub mod es;` in `lib.rs`

## Out of scope

- the gate (R-14)
- sending requests

## Acceptance criteria

- [ ] `parse_console("GET /orders/_search\n{\"size\": 1}")` → one `EsRequest { Get, "/orders/_search", Some("{\"size\": 1}") }`; a path without leading `/` gets one; method case-insensitive
- [ ] two requests separated by blank lines; a request without body → `None`; body lines kept as written (NDJSON stays multi-line), trailing blank lines trimmed
- [ ] `#` and `//` lines outside a body are skipped; text before the first request line (other than comments/blank) → `Err` naming the line number; an unknown method word at column 0 is body text of the previous request
- [ ] query string kept in `path` (`/_cat/indices?v`)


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
