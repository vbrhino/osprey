# Review brief R-02 — facet: test-coverage

You review ONE facet of card R-02. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the HTTP client and the UI test harness pinned, so that the Elasticsearch, UAT and perf cards build on them.

## Scope

- `Cargo.toml` (+ `Cargo.lock`)

## Out of scope

- any code

## Acceptance criteria

- [ ] `[dependencies]` gains exactly `ureq = { version = "=3.4.3", default-features = false, features = ["rustls"] }`
- [ ] a new `[dev-dependencies]` section holds exactly `egui_kittest = { version = "=0.37.0", features = ["eframe", "snapshot", "wgpu"] }`
- [ ] `cargo build`, clippy, fmt and `cargo test -q` green; `cargo tree -d -e normal | grep -i rustls` shows one rustls version (paste it in the report)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
