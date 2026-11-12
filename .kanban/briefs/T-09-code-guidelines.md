# Review brief T-09 — facet: code-guidelines

You review ONE facet of card T-09. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the full app frame and the editor measured, so that streaming and typing regressions show.

## Scope

- `examples/perf_frames.rs`: `app_stream_5_links`, `app_idle_1m`, `editor_type_5k` on fake handles; `src/ui/app.rs`: `#[doc(hidden)] pub fn with_spawners` wrapping `with_worker`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] same JSON line format; no network and no store outside a temp dir
- [ ] baseline line per scenario appended under `~/Agent/ce/mssql-ui/perf/`
- [ ] any scenario over 16 ms p95 is reported (no fix here)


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
