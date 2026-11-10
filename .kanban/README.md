# Board — mssql-ui

Rust SQL Server client, performance first. Target design: `.kanban/architecture.md` (wins over any card
that disagrees; a card that needs a different interface goes back to the overseer, not around it).

## Experiment

Every build card is implemented by the local model (`tier: local`, Qwen on Strata, one request at a
time). Claude refines, writes the plans and does all reviews. Cards are deliberately small: one file,
≤ ~200 lines, interface handed over, so a card fits the local context with room for compiler output.

Run:
```
KANBAN_TIER_MECHANICAL=local KANBAN_TIER_STANDARD=local KANBAN_TIER_HARD=local \
KANBAN_ESCALATE_TIER=local KANBAN_ADVISORY_TIER= kanban-flow --repo ~/Work/mssql-ui
```
Work branch: `build`. Never `main`.

## Columns

| Column | WIP | Actor |
|---|---|---|
| 1-requirement | — | overseer |
| 2-plan | — | overseer (writes the brief) |
| 3-review-plan | — | overseer |
| 4-implement | 2 | local implementer |
| 5-review-implement | 4 | 3 reviewer sessions + overseer (functional) |
| 6-done | — | — |

On this board the plan **is** the brief: `.kanban/briefs/<id>.md` (no separate `plans/<id>.md`).
A card is pullable when every `depends_on` id is merged (kanban-flow) / in `6-done` (manual).

## Card types

All cards are `build` (1 → 2 → 3 → 4 → 5 → 6). No evidence/decision cards: the library choice is in
`architecture.md`.

`backlog`: a parked nice-to-have in `1-requirement`. kanban-flow skips it; it becomes `build` once refined
and briefed.

## Standards

- Rust 2024, stable. `cargo fmt`, `cargo clippy --all-targets -- -D warnings` clean.
- No `unwrap()`/`expect()` outside tests and `main.rs`; errors as `thiserror` types or `String` messages in events.
- No new dependency, no `Cargo.toml` edit (only the dependency cards M-01, N-01 and P-01 edit it).
- Public items get a one-line `///` doc. No comments that restate the code.
- Tests live in a `#[cfg(test)] mod tests` at the bottom of the file they test (live-server tests: `tests/live.rs`).
- Every test catches a plausible bug, named in a one-line comment above it. No test for coverage only,
  no two tests for the same bug, no tests of private helpers.
- Hot path: no per-cell allocation, no formatting in the UI thread.

## Review: architecture

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## Review: code-guidelines

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## Review: test-coverage

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## Review: functional

The overseer, personally: the card's Story, Scope, Out of scope and Acceptance criteria. Nothing else.
