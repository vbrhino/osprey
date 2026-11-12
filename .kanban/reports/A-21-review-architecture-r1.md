# A-21 review — architecture, round 1

Scope check: diff touches only `src/db/worker.rs` and `tests/live.rs`; no new public signatures, no Cargo/lib/mod changes. Threading intact (DB thread owns clients, `AtomicBool` flag, no new channels). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` pass.

Findings:
- src/db/worker.rs:1035-1046 — `cancellable` duplicates the poll loop of `wait_for` (:1019-1032); two near-identical pin+timeout loops. Why: two places to keep in step; low, acceptable since `wait_for` is typed to tiberius errors.
- src/db/worker.rs:421-422 — `handle` clears the cancel flag at the start of every command. A Cancel pressed after the UI sent a command but before the worker dequeued it is lost (explore/definition/etc. now share the race that `Run` already had at :765). Why: tree request cancelled right after send may not cancel; bounded by the 50 ms poll, low.
- src/db/worker.rs:513,575,… — `let read = read(...)` shadows the new fn `read` with a local of the same name in six arms. Why: readability only; rename fn (e.g. `read_fixed`) if touched again.

No gaps against the card: every `.await` on the client now goes through `wait_for`/`cancellable`; tree and catalog reads cancel via `read`; half-open-proxy and tree-cancel tests exist in `tests/live.rs`.

VERDICT: accept

KANBAN-DONE A-21
