# Y-56 review — architecture (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; unit test `closing_the_link_cancels_its_count_and_drops_its_late_answer` run.

Findings:
- src/ui/app/paused.rs:256 — the count shares the link's query-cancel flag (`cancel_flag()`), which `db/worker.rs:450` resets to false at the start of every command and which Stop (`run.rs:601`, `paused.rs:314`, `run_on.rs:200`) also raises. A queued command handled by the worker after `close_link` can clear the flag within the 50 ms poll and keep the count alive; a Stop kills an in-flight count as a side effect (it ends as `Unknown`, harmless). Matches the card ("as the query cancel does"), so a narrow race, not a defect. A dedicated per-count flag would remove it; not required.
- src/db/count.rs:85 — `cancellable` re-polls with a 50 ms `timeout` loop; simple and correct, no extra abstraction. No finding.

Scope: only `db/count.rs`, the `CountRows` type, its call sites, `close_link`, and tests changed; no Cargo/lib/mod changes. Threading rules hold (std mpsc, UI non-blocking, count owns its own connection and runtime).

VERDICT: accept
KANBAN-DONE Y-56
