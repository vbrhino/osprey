# Y-56 review: code-guidelines r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are all clean. The card's Standards section was empty, so I judged against the brief's Rust idiom list.

Findings:

- src/db/count.rs:~52-58, ~66-71 (low, taste) — the `read` async block ends in `Ok::<i64, String>(rows)`, and the `u64::try_from` conversion then happens outside it. Folding the conversion into the block would drop the turbofish and the `and_then`. Not a defect.
- src/ui/app/connection.rs:279 and src/db/worker.rs:450, 837, 942 (note, no action) — the count shares the link's query cancel flag. Two consequences:
  - Stop on the query also kills a running count. This is within the card's "as the query cancel does".
  - The worker resets the flag to `false` when it starts a query. After `close_link` raises it, the link is dropped immediately, so the reset cannot race in practice.
- tests/live.rs ~1646-1652 — `Arc::new(AtomicBool::new(false))` is inlined and `rustfmt` splits the call over several lines. Fine.
- Idiom otherwise clean: there is no clone churn, `match` is used over `if let` chains, there is no dead code, and there is no `#[allow]`.
  - `cancellable` re-polls the pinned future instead of restarting it.
  - `Ordering::Relaxed` is fine for a stop flag.
  - Constants are named and documented.

VERDICT: accept

KANBAN-DONE Y-56
