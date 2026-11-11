# Review brief R-18 — facet: code-guidelines

You review ONE facet of card R-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to create an Elasticsearch connection and run console requests on it, with read-only enforced, so that ES is a first-class engine.

## Scope

- `src/engine/mod.rs`: `Kind::Elastic`
- `src/ui/link.rs`: `Backend::Es`
- app spawner for ES threads (`App::new`/`with_env`/`with_worker` shim)
- `src/ui/profiles.rs`: form for ES

## Out of scope

- tree and index tabs (R-19)

## Acceptance criteria

- [ ] `Kind::Elastic`: label `elasticsearch`, display `Elasticsearch`, port 9200, caps all false, `check_read_only` = `es::console::parse_console` then `es::readonly::check_read_only` per request (text that does not parse counts as a write); `ALL` has three kinds; the store reads and writes `elasticsearch`
- [ ] `Backend::Es(EsHandle)` answers every verb; a connected ES link runs a tab's script through the normal run gate (read-only refusal opens the override dialog as for SQL — tested with a fake ES handle)
- [ ] the profile form offers the three kinds from `Kind::ALL`; for ES the labels read `Host or URL`, `Default index (optional)`, `User (empty = API key in password)`; switching kind moves a default port to `Kind::default_port`
- [ ] the editor hint for an ES tab reads `GET /index/_search — Ctrl+Enter or Run`
- [ ] history records ES scripts under the ES `DbKey`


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
