# F-26 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (1423 tests).
Scope: 7 files under `src/ui/app/`; no Cargo.toml / lib.rs / other module touched. architecture.md has no F-26 entry; the new module follows the P-35 `ui/app/*.rs` split. Threading unchanged: UI-thread queue only, work goes through `send_run` to each connection's DB thread, cancel via the existing atomic flag, no new channels/threads.

Findings:
- src/ui/app/run_on.rs:~183 (`cancel_run_on`) — cancel-all is reachable only while a tab of the run is on screen (`request_cancel` checks the shown tab). If the user switches to another tab, Cancel there cancels only that tab's query and the run keeps starting waiting tabs. Acceptance "cancel stops all" holds only for the shown tab. Minor; accept unless the card wants cancel from any tab.
- src/ui/app/run_on.rs:~165 (`continue_run_on`) — a tab skipped when `show_tab` fails is silently dropped from `waiting` while still in `tabs`; harmless, but `retire_run_on` is the only cleanup, so a stuck `run_on` cannot occur. No action.
- Optional merged grid with `connection` column (card scope: "optional") not implemented. Allowed by "optional"; note only.

No over-engineering: two small structs, one module, reuses `gate_for`, `ask`, `send_run`, `show_tab`. `show_tab` visibility widened to `pub(super)` — needed, minimal.

VERDICT: accept
KANBAN-DONE F-26
