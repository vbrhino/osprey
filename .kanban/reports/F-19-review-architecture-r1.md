# F-19 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope clean: no `Cargo.toml`, `lib.rs` or other-module changes; the DB thread owns the client; `std::sync::mpsc`; UI sends a command and drains events.

## Findings

- src/ui/app/details.rs:11 (called per frame from src/ui/app/view.rs:~507) — `load_details` skips only `Loading`/`Ready`, so a `Failed` tab re-sends `TableDetails` on every frame the Details view is on screen. The doc comment says "an answer that failed is asked for again" but nothing gates it: failure → next frame → new request → failure → ... A permanent failure (table dropped: `not found: ...`, no permission, dead reader) becomes an unbounded request loop against the server, with the error flickering between spinner and message. Breaks the criterion "loads once per open". Fix: also skip `Failed` (retry only on a fresh open of the view or an explicit user action). The test covers only the Loading/Ready path; add a `Failed` case asserting no second request.

## Not findings (checked)
- Event routing in `session.rs` and `failure_of` in `worker.rs` are complete for the new command/events.
- `awaiting_details` matching on `Loading(request_id)` correctly drops stale and closed-tab answers.
- Size fallback uses `sys.partitions`, not `dm_*`, and is unit-tested.

VERDICT: rework

KANBAN-DONE F-19
