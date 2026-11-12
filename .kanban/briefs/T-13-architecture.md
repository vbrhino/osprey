# Review brief T-13 — facet: architecture

You review ONE facet of card T-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output, row counts and every error of a batch, so that the app can show what a script did.

## Scope

- vendor `tiberius 0.13.0` under `vendor/tiberius` with a minimal patch, wired with `[patch.crates-io]` in `Cargo.toml`: `QueryItem` (or a side channel on `QueryStream`) yields `Info` messages and `Done*` row counts; errors after the first are kept
- a `vendor/tiberius/PATCH.md`-free approach: the diff is described in the crate's top-level doc comment and in `.kanban/architecture.md` Libraries

## Out of scope

- using the messages in the UI (A-13, F-15)

## Acceptance criteria

- [ ] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [ ] two errors in one batch are both reported
- [ ] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [ ] all existing tests green


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# T-13 review — architecture (r1)

Scope checked: `git diff build...HEAD`. Non-vendor changes: `Cargo.toml` (`[patch.crates-io]`, required by the card), `Cargo.lock` (registry source dropped, expected), `.kanban/architecture.md` Libraries row, `src/db/worker.rs` (+2 lines, a no-op arm the new variants force on an exhaustive match), `tests/live.rs` (+94). No other module, no `lib.rs`/`mod.rs` touched. Threading unchanged: worker still owns the client on the DB thread, no new channels.

Vendor: `b265dee` matches `~/.cargo/registry/.../tiberius-0.13.0` byte for byte (only `.cargo-ok`/`Cargo.lock` absent). Patch against it: 5 files, +89 −17 (`lib.rs`, `token_done.rs`, `token_info.rs`, `stream/query.rs`, `stream/token.rs`). Small, no new traits/generics, documented in the crate doc comment and the Libraries row.

`cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: green (1265 + smaller suites pass; live tests ignored without `MSSQL_TEST_*`, not run here).

## Findings

- `vendor/tiberius/src/tds/stream/query.rs:130` — `forward_to_metadata` now stops at an `Error`/`Info`/count token, so `Client::query`/`simple_query` return `Ok(stream)` for a batch that starts with a server error; upstream returned that `Err` from the call itself. All in-repo callers (`worker.rs:1139`, `worker.rs:1159`, `health.rs:272`, `catalog.rs:493`) handle both paths, so no defect today, but it is a public-contract change of the patch that neither the crate doc comment (`vendor/tiberius/src/lib.rs:4`) nor the `architecture.md` Libraries row lists. Add one clause ("errors surface while iterating, not from `query`/`simple_query`") so a later caller does not rely on the upstream timing.
- `vendor/tiberius/tests/query.rs:546`, `:590` — exhaustive `match` on `QueryItem` no longer compiles with the three new variants. Nothing runs the vendored test suite (not a workspace member), so the vendor dir now carries a test tree that cannot build. Either note in the doc comment that upstream tests are not maintained, or leave as is; low priority.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
