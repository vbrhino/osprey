# Review brief A-04 — facet: code-guidelines

You review ONE facet of card A-04. You do not fix anything; you do not commit.

## The card
## Story

As a user of a protected profile, I want its rows never sent to a cloud AI provider, also after the connection closed, so that the local-only promise holds.

## Scope

- `ai_local_only` read from the stored profile of `tab.profile_id`; unknown profile → local-only (fail closed)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: local-only profile, run, disconnect → non-local providers are not listed and a request through one is refused
- [ ] test: a tab whose profile was deleted counts as local-only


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

# A-04 review — code-guidelines (r1)

Checked `git diff build...HEAD` (src/ui/app/ai.rs, src/ui/app/tests/ai.rs). `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean. The brief has no `## Standards` section, so only the listed Rust idioms were judged.

Findings: none actionable.

- `ai.rs` `ai_local_only`: `Option::and_then` + `is_none_or` encodes fail-closed in one expression; no clone, no allocation, no `#[allow]`.
- `&mut self` follows from `tabs.active()` returning `&mut Tab`. The hoisted `local_only` bindings are required by the borrow checker (`&self.ai_providers` is borrowed in the same expression), not dead code.
- Tests: no dead code, no clippy silencing. The `connect_local_only` and `the_local_only_rule_refuses_nothing_else` profile loops are a small duplication, below the rework bar.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
