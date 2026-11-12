# F-15 implement r1 — blocked

## Changed
Nothing. No code written, no commit.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` on the unchanged tree: green.

## Blocker 1: the worker cannot see info messages
- `STATISTICS IO/TIME` output arrives only as TDS INFO tokens.
- tiberius 0.13.0 (`Cargo.toml:11`) does not expose them:
  - `QueryItem` has only `Row` and `Metadata` (`tiberius-0.13.0/src/tds/stream/query.rs:328`).
  - `ReceivedToken::Info` is crate-private (`src/tds/stream/token.rs:150`) and the query stream drops it.
  - The only trace of a message is a `tracing` DEBUG event in `get_info` (`token.rs:404`).
- The app has no direct `tracing` dependency; `Cargo.toml` is off-limits. `tracing` is in `Cargo.lock:4297` as a transitive crate only.
- `src/db/worker.rs` (`run_batch`, ~l.1032) handles no messages today, `PRINT` included.

## Blocker 2: no binding signature
`.kanban/architecture.md` has no signature for this card: no parser in `sql/`, no messages `Event` variant, no `Command`/editor-toggle field (only the one-line mention at l.1272). Any public item would go beyond the architecture.

## Options for the overseer
- (a) Allow a direct `tracing` dependency. The worker captures messages with a subscriber scoped to its thread around each run (message text only, enough for the parser).
- (b) Vendor or patch tiberius so Info tokens surface as a `QueryItem`.
- (c) Redesign on actual-plan counters from STATISTICS XML. This changes the acceptance criteria (raw messages and the non-English fallback disappear).

Whichever is chosen, `architecture.md` needs: a messages `Event` variant, a parser signature in `sql/`, and the toggle's place in `Execute`/editor state.

KANBAN-BLOCKED F-15 — tiberius 0.13.0 exposes no info messages and the architecture has no signature for them
