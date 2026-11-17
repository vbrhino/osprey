# Y-42 review r1 — test-coverage

`cargo test -q`: green (1906 unit passed; live tests are `#[ignore]`, not run here).

Acceptance criteria:
- live 3 entries / `time id type order` / `billing · 1 pending`: `tests/live_redis.rs` `a_stream_key_opens_as_a_timeline_with_the_groups_that_read_it` (+ unit `groups_frame` pill text). Covered.
- missing field leaves empty cell, not shifted: `reply.rs` `a_stream_page_is_a_timeline_…` (third entry `None`, second entry has reversed field order). Covered; also the cross-page case in `key_bodies.rs`.
- only XREVRANGE / XINFO GROUPS / XINFO CONSUMERS: live `a_stream_tab_reads_a_stream_without_touching_it` via RecordingProxy, exact-list assert on `X*` commands. Covered (live-only; no unit-level guard, acceptable).

Findings:

1. `src/ui/key_view.rs` `idle_text` — pure helper, only the `1m 32s` branch is tested (via the readers pane). The `<60s`, `h mm`, `d hh` branches and their zero-padding (`2h 04m`) have no test; an off-by-one in `% 60` / `/ 24` or a dropped `{:02}` passes. Add a table test over 47_000, 252_000, 7_440_000, 273_600_000 ms.
2. `src/kv/reply.rs` `key_header` — no test where the `XINFO GROUPS` slot is an error reply (ACL denies `XINFO`, or Redis refuses). The code claims "one refused reply costs only its own figure"; a bug that makes `stream_groups` panic/misparse or shifts `figures` on an error value is uncaught. Add a `key_header(.., [.., Value::ServerError/…])` case asserting `groups` empty and ttl/memory/encoding intact. Same for a stream whose pipeline reply is short (`rest.len()==0`, the `saturating_sub` path).
3. `src/ui/app/events.rs` `file_readers` / `tabs.rs` `awaiting_readers` — the stale-answer rule ("answer of a group since replaced, or of a tab since closed, is dropped") has no test. Plausible bug: click billing, click shipping, billing's late `KeyConsumers` overwrites shipping's pane. Add an app test: two clicks, deliver the first request_id's answer, assert pane still `Loading`/second group; and one for a closed tab.
4. `src/ui/app/events.rs` `KeyConsumersFailed` — app-level path untested (only `show_readers` drawing of `Failed` is). A mis-wired event (Failed filed as Ready, or dropped) is not caught. One app test sending `KeyConsumersFailed` and asserting the message is drawn.
5. `src/ui/tabs.rs` `KeyTab.readers` lifecycle — nothing asserts the pane is cleared/kept when the key tab re-reads (refresh, reopen on another key). A readers pane for group `billing` of an old stream staying on a new key is a plausible bug; pin the intended behaviour.
6. `src/ui/app/events.rs` `append_page` — the capacity branch (`text_bytes + … > limit` → `CapacityError`) of the merge path is untested; the merged set silently exceeding the byte limit would pass. Add a small-`limit` call in the merge case.
7. `src/kv/reply.rs` `shown()` test helper copies the implementation's conversion (`from_timestamp` + `with_timezone(Local)` + same format), so the unit test cannot catch a wrong conversion that the code and helper share (e.g. ms/s mix-up, wrong format); only the ignored live test checks independently. Cheap fix: also assert a TZ-independent fragment (e.g. `.300` ms suffix and `2023-11-1` prefix) in the unit test.
8. `src/kv/reply.rs` `timeline` — empty page (no entries) not tested: expected columns `time`,`id` and zero rows; a stream with all entries trimmed by a filter/cursor is reachable.
9. `src/kv/worker.rs` `reopens` now includes `KeyConsumers` and `read_page` picks `timeline` by `kind == "stream"` (case-sensitive) while `groups_command` matches case-insensitively — no test pins the two to agree (a type string `Stream` would give a shaped page with groups). Low severity.

VERDICT: accept

KANBAN-DONE Y-42
