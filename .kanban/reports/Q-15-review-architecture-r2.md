# Q-15 review — architecture (r2)

Delta checked: `7a86f04..6c5630d` (3 commits). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (793 passed).

## r1 findings

1. **Fixed.** `app.rs:448-469`: `ContextChanged` loads history and clears `use_error` only when `is_active(profile_id)`. `is_active` (`connection.rs:68`) reads the tabs directly, not the mirror. A background link that comes to the front later gets its log through `sync_shown_link`. The same guard now covers `UseFailed`, `Connected`, `settings_error` (`run.rs:113`, `run.rs:531`) and `favorites_error` (`panels.rs:66-72`).
2. **Fixed.** `with_link` is removed and every caller uses `link`/`link_mut`. There is no Vec remove/insert per event any more.
3. **Fixed.** `view.rs:276-279` stops with `TAB_GONE` when the tab is gone. `show_tab` (`view.rs:305-321`) no longer clones the buffers and ends the walk once `select` stops changing the tab. Checked with one and with N tabs: it terminates and returns false when the id is missing.
4. **Addressed.** The mirror refresh is renamed `sync_active_tab` and its contract is documented. Every place that decides something on screen uses `is_active`, which reads the tabs, so it cannot be stale.
5. Non-blocking, unchanged. The `link.rs` edit stays in line with architecture.md:897.

The fix introduced no new defect. Threading rules are unchanged.

VERDICT: accept

KANBAN-DONE Q-15
