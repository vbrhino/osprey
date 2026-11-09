# M-06 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/protocol.rs`. `Command`, `Event`, `Batcher` (`new`, `current`, `row_done`, `flush`) match `architecture.md` exactly, with no extra pub items, traits or generics. No `Cargo.toml`, `lib.rs` or `mod.rs` changes. The file has no threading or channel code, so it cannot break the threading rules.

Checks: `cargo fmt --check` passes. `clippy --all-targets -D warnings` is clean. `cargo test` passes 25, with 1 ignored. The 5 `db::protocol` tests ran only on a fresh target dir.

## Findings

- `src/db/protocol.rs:15` — the doc on `Execute.sql` says "The script to run, already split into batches." That is wrong: `sql` is one `String`, and `architecture.md` has the worker run `split_batches` on `Execute`. It matters because M-08 builds on this contract, and the doc invites it to skip the split or to expect pre-split input. Rewrite it as "The script to run; the DB thread splits it into batches on `GO`."
- `src/db/protocol.rs:78` (nit) — the `columns` field duplicates `current.columns()`. You could clone from `self.current.columns().to_vec()` when starting a new chunk and drop the field. This is optional and not a blocker.
- Environment, not this card: `CARGO_TARGET_DIR=/Users/rhino/.cache/mssql-ui-target` is shared across worktrees. In that dir `cargo test` ran a stale lib that contained M-09's `ui::grid` tests and none of the `db::protocol` tests, and it still reported ok. Reviewers and gates that rely on that dir can pass without running the card's tests. Use a separate target dir per worktree, or check with `cargo test -- --list`.

VERDICT: accept

KANBAN-DONE M-06
