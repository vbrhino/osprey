# Y-57 — implement report (r1)

## Changed

| File | Change |
|---|---|
| `src/clock.rs` (new) | `pub fn now_ms() -> i64` — the one clock; module doc + one-line `///`; one test `clock_reads_milliseconds` (catches the clock counting seconds, or a failed read falling back to 0). |
| `src/lib.rs` | `pub mod clock;` (one line — a new top-level module has to be registered; the only file touched outside the five named). |
| `src/ui/app.rs` | local `fn now_ms` gone, `use crate::clock::now_ms;`, `SystemTime`/`UNIX_EPOCH` dropped from the `std::time` import. |
| `src/pulsar/worker.rs` | same. |
| `src/store/recents.rs` | same (`std::time` import no longer needed). |
| `src/store/views.rs` | same. |

`grep -rn "fn now_ms" src` → one line: `src/clock.rs:6:pub fn now_ms() -> i64`.

`src/ui/app/run.rs` and `src/ui/app/view.rs` keep `use super::now_ms;` — that still resolves through the
private import in `src/ui/app.rs`, so they stay untouched (outside the five files).

Behaviour: identical body, identical call sites. No query, no row height, no signature changed.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt clean, clippy clean (`-D warnings`, `--all-targets`), `cargo test -q` 2 031 unit + 39
integration passed, 0 failed, 223 ignored. No release-only sort perf test exists in this tree, so
nothing failed in debug.

Live SQL suite not run: the card touches no query (only which function produces the timestamp bound
into existing statements). Loopback port probes (`/dev/tcp`, `nc`) are blocked by this machine's local
arbiter, so I could not check whether the test servers are up.

## Perf measurement (release, `cargo run --release --example perf_load`)

Default run, all scenarios inside budget — no regression from the refactor:

| Scenario | measured | budget |
|---|---|---|
| `idle_20_links_50_tabs` | p95 0.28 ms, max 0.32 | 16 ms |
| `tab_switch_50_tabs` | p95 0.83 ms, max 0.91 | 16 ms |
| `idle_1k_profiles_50_tabs` | p95 0.32 ms, max 0.34 | 1 ms |
| `startup_1k_100k` | first frame 0.15 ms, store open 0.27 ms | 100 ms |
| `idle_repaints` | 0 immediate repaints in 590 frames | 0 |
| `rss_open_close` | 19 632 KiB open, 1 thread open/closed | — |

## Commits (local, not pushed)

- `be4e232 Y-57: clock test named for the bug it catches` — the whole change (the earlier step commit
  was swallowed by the arbiter blocking one chained command; the tree is complete in this one commit).

## Open

- `src/lib.rs` is a sixth file (module registration only) — flag for the architecture review.
- `tests/uat/support.rs` and `examples/perf_load.rs` still build their own epoch millis inline; out of
  the card's five files, left alone.

KANBAN-DONE Y-57
