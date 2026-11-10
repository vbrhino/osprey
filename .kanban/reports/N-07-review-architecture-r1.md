# N-07 review — architecture (r1)

Scope checked: `git diff build...HEAD` (commit 337f60d) touches only `src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/session.rs`, the files the card names. No `Cargo.toml`, `lib.rs` or `mod.rs` change.

- `Command` matches `architecture.md:226-230` exactly: `Explore { request_id: u64, node: Node }`, `UseDatabase(String)`, in spec order. Still no `Debug`, as the doc comment explains.
- `Event` matches `architecture.md:231-244` exactly: `ContextChanged(DbKey)`, `Explored { request_id, node, items: Vec<Item> }`, `ExploreFailed { request_id, node, message }`, `UseFailed { database, message }`. `#[derive(Debug)]` still compiles because `Node`, `Item` and `DbKey` all derive `Debug`.
- Worker placeholder arms answer `ExploreFailed`/`UseFailed` with `"not implemented"` through the existing `send` (notify after every event). No blocking and no new channel type; the client stays on the DB thread.
- Session: the new events are a no-op arm, so session behaviour does not change (N-15 is out of scope).
- No new traits, generics or abstractions.
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` pass: 121 tests pass, 8 are ignored.

Findings: none.

VERDICT: accept
KANBAN-DONE N-07
