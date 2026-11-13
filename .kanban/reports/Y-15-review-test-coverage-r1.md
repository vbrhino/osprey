# Y-15 review — test-coverage r1

Diff: `src/es/index_query.rs` only (+13): `console()` escape + test `console_escapes_the_highlight_tags`. `cargo test -q` green.

Findings:
- src/es/index_query.rs:284-292 — no test feeds `console()` output into `reply::shape`/`asks_marks`; the existing `marks_are_detected_as_raw_char_and_lowercase_escape` (reply.rs:557) uses hand-written bodies — if the escape casing/format in `console()` drifted from what `asks_marks` accepts (it lowercases, so uppercase is safe; a different form like `\u{e000}` is not), the match column would silently vanish and no unit test fails. Scope bullet "detection of marks still works" is only covered by the live-ES test. Minor: add a round-trip (console body → `EsRequest` → `shape` → first column `match`).
- src/es/index_query.rs:289 — test asserts only `search` path; replace runs on the whole body, so the test would not catch a regression if marks were emitted by another path — acceptable, low value to add.
- AC1 / AC3 are live-ES (`#[ignore]` UAT in tests/uat/es.rs:81, Y-13 test) — not runnable here; not verified by me.

AC2 (console contains ``, no raw U+E000/U+E001): covered; test fails if the replace is removed (raw chars would remain, escapes absent).

VERDICT: accept
KANBAN-DONE Y-15
