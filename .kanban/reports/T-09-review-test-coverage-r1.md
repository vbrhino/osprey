# T-09 review — test-coverage (r1)

Ran `cargo test -q --example perf_frames`: 13 passed. Baseline file `~/Agent/ce/mssql-ui/perf/baseline-2026-11-11.jsonl` holds the three new lines (all under 16 ms p95, none over). JSON format is pinned by the existing `the_json_line_has_the_seven_keys`.

Findings (minor, none a defect against an acceptance criterion):

- examples/perf_frames.rs:~934 `the_stream_scenario_streams_into_every_connection` — name claims every connection streams; `app_stream` only checks that the active tab's status text contains `chunk_rows * frames` (substring, e.g. "200" for 3x50x4... any text containing that digit run passes) and that each fake got a query id. A connection whose rows never reach its tab (inactive tabs) goes unnoticed. Why it matters: the "5 links streaming" load could silently be 1 link. Fix: assert per-connection received rows (count rows sent per Fake) or compare to exact status text.
- examples/perf_frames.rs (app_stream/app_idle/editor_type) — no test for the hermetic criterion ("no network, no store outside a temp dir"): nothing asserts the store is in-memory/no worker thread is spawned (e.g. spawners called, no real `Store::open` path). A regression to a real spawner/store would still pass all tests. Low risk given construction is local to `fake_app`, but the criterion is untested.
- src/ui/app.rs:321 `App::with_spawners` — no direct test; covered only indirectly through the three scenario tests (adequate). Not a finding unless taste demands one.
- examples/perf_frames.rs `the_editor_scenario_types_into_the_editor` uses 300 chars/3 frames; the `held >= chars + frames` check is inside the function, so test is meaningful. No issue.

VERDICT: accept

KANBAN-DONE T-09
