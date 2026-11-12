# V-03 review — architecture (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all clean.
Threading holds: UI polls `try_recv()` per frame, count runs on its own `std::thread` with its own connection, `std::sync::mpsc`, DB thread untouched.

Findings:

- src/ui/app/paused.rs:236-243 — password resolution (session password, else keychain) is copy-pasted from `connection.rs:171-174`. Divergence risk (the original handles the keychain error; this one swallows it into `None` → "unknown"). Extract one helper both call. Minor.
- src/db/count.rs:25 — no cancel/timeout on the count query. "No" / Back drops the receiver (`ask_all`/`back_from_all`) but the thread and the server-side `COUNT_BIG` keep running; on a 40M-row table that is a long scan the user already declined. Acceptable for the card; note as a known gap. Minor.
- src/db/count.rs:25-28 — read-only gate is applied only when `cfg.read_only`; the architecture's second guard (backstop transaction) is not used. The query is a fixed `SELECT COUNT_BIG(*)` wrapper, and `start_count` already runs `gate_for`, so the double check in `count()` is redundant but harmless. No action.
- src/db/worker.rs — `CONNECT_TIMEOUT`, `ConnectError`, `connect` widened to `pub(super)`: minimal and needed; `ConnectError` visibility is only required because `connect`'s signature exposes it. Fine.
- `.kanban/architecture.md:159,168` — module tree does not list `sql/count.rs` / `db/count.rs` (tree is already stale for `params`, `health`). Doc gap, not a code defect.
- `paused::CountRows` boxed closure — injected for tests; one indirection, justified by the offline UI tests. Not over-engineering.

No defects in this facet: scope is contained (two new files, one-line `mod` additions, `paused.rs`/`app.rs` wiring), no new traits/generics, UI never blocks.

VERDICT: accept

KANBAN-DONE V-03
