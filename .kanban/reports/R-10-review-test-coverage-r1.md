# R-10 review — test-coverage (round 1)

Ran `cargo test -q`: 898 lib tests pass.

Findings:

- src/engine/mod.rs:96 (`check_kv_script`, blank-line skip) — no test. `parse_line("")` yields no args and `kv::readonly::check_read_only(&[])` returns `Err("empty command")`. Dropping the `is_empty()` skip would make `"GET a\n\nGET b"`, a trailing newline or an indented blank line count as writes and prompt a confirm on every read-only script. No test has a blank line, so this regression passes the suite. AC 3 says "every non-empty line". Add `Kind::Redis.check_read_only("GET a\n\n  \nGET b\n")` → Ok.
- src/engine/mod.rs:79 (`Kind::check_read_only`) — the AC 3 contract has no direct test on the method. The only coverage is indirect through `decide` in `run_gate`. Missing in `engine::tests`:
  - Mssql delegates to the SQL classifier (`SELECT 1` Ok, `DELETE FROM t` Err).
  - Redis all-read multi-line script → Ok.
  - Redis write on a later line → Err with that command's reason.
  - Empty script on both kinds.
  A swapped match arm or a first-line-only loop would pass the suite as it stands, because the `decide` tests only cover single or two-line scripts with the write on line 2 (`kv_override_asks_with_the_redis_reason`).
- src/ui/app/run.rs:171 (`App::kind`, default fallback) and the call in the explain/actual-plan path at :203 — the kind is now taken from the link. No test shows that `gate_for` or the plan path routes a Redis profile to the Redis classifier. The old `is_kv()` branch had the same gap. Replacing `self.kind(profile_id)` with `Kind::default()` would be undetected. This is the real behaviour change of the card. If `App` is hard to build in a test, extract the pure `kind` lookup, or accept as a known gap.

Not findings:

- The caps table test is a full table for both kinds (AC 2 ok).
- Label round-trip and `default_port` tests are fine. The store tests pin the literal `"mssql"` label, so the label stays stable.
- The `decide`/`decide_kv` tests were all ported to the new signature, with the Redis cases on `Kind::Redis` (AC 4 ok).
- The port-switch tests in `ui/profiles.rs` still cover `Kind::default_port` (AC 5 ok).

VERDICT: rework
KANBAN-DONE R-10
