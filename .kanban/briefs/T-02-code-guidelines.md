# Review brief T-02 — facet: code-guidelines

You review ONE facet of card T-02. You do not fix anything; you do not commit.

## The card
## Story

As a user with a 20 000-object catalog, I want completion to answer in about a millisecond, so that typing never stutters.

## Scope

- `src/ui/complete.rs`: `object_class` without `format!`, `fold` with an ASCII fast path, early stop at `limit`
- `examples/perf_core.rs`: scenario `complete_20k`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `complete_20k` (20 000 objects × 12 columns, tails `SEL`, `FROM obj`, `o.col`) p95 ≤ 1.5 ms (today ~5–6 ms)
- [ ] existing completion tests pass unchanged
- [ ] no `format!` or `to_lowercase` in the per-object path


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
