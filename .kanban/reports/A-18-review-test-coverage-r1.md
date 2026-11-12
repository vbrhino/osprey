# A-18 review — test-coverage (r1)

Unit tests pass (14 + others); live tests are `#[ignore]` and were not run.

- src/engine/mod.rs:168 `check_kv_script` — changed to `words(&args)` and skips `is_comment` lines, but no test covers it. Criterion 3 (`# comment` + `PING`) is only tested in the live worker test, which goes through `worker::execute`, not the engine gate. A regression there (comment line parsed as command `#`, refused on a read-only profile before it reaches the worker) is caught by nothing offline. Add a unit test: `check_kv_script("# c\nPING")` is Ok, `"# c\nSET a b"` is refused, and a script with `GET "\xff"` is Ok (the lossy-words path).
- src/kv/command.rs:28 `is_comment` — no unit test (leading whitespace `  # x`, `#` alone, `PING # not a comment` false). Pure helper; cheap to cover.
- src/kv/worker.rs:705 `glob_escape` — now byte-based, signature changed, still no unit test. Only the live test `a_prefix_holding_a_glob_character...` covers it. Add: `*?[]\` escaped, non-UTF-8 byte `0xff` passes through unchanged. This is the piece that makes a binary folder prefix match.
- src/kv/worker.rs:660 `usage_of` — now escapes the key, but the test passes only ASCII `b"a"`. A binary key (`&[0xff]`) → `key == "\\xff"` is not asserted; the analyse path (Criterion 1, "does not fail the tree scan") has no binary coverage, live or unit. Add one assertion.
- tests/live_redis.rs:946 — binary-key live test only covers a key whose escape is unambiguous. Missing the literal-backslash case (key text `a\xff` typed as bytes vs. the key `a` + 0xff) — covered offline by the round trip, so low severity.
- src/kv/command.rs `escaped_bytes_round_trip_through_unescape` — good, but the non-UTF-8 fallback branch of `unescape` (`_ => name.as_bytes()`, e.g. a prefix with a lone `"` or unterminated escape) is untested. A prefix like `a"b` must stand for itself; breaking that silently lists the wrong folder.

VERDICT: rework
KANBAN-DONE A-18
