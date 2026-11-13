# Y-09 review — architecture (r1)

Checked: `git diff build...HEAD`, `cargo test -q` (green). Scope: main.rs, tests/ctrl_a.rs, tests/mod.rs, tests/redis.rs. No Cargo.toml / lib.rs change; no new deps (chrono, directories already present). Hook is std-only, no new threads or channels; UI/DB threading untouched.

## Findings
- src/main.rs:29 — `crash_log_path` repeats `ProjectDirs::from("", "", "osprey")` (also in src/diag/mod.rs:203, src/store/db.rs:243) — a fourth copy of the app-name literal; a rename would split crash.log from the store. Minor, not blocking (architecture.md names no crash-log signature; helper-sharing would touch other modules, outside card scope).
- src/main.rs:~141 (test) — `take_hook()` at end resets the process hook to default instead of restoring the previous one; harmless today (no other hook-dependent test in this binary), but fragile if one is added.
- src/ui/app/tests/ctrl_a.rs — card goal "cause of any panic fixed" and report "names the panic or states none reproduced": report states none reproduced; consistent with acceptance. No defect.

No over-engineering: no traits/generics added; the three `pub(super)` widenings in redis.rs are the minimum for reuse.

VERDICT: accept

KANBAN-DONE Y-09
