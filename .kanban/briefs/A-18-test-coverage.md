# Review brief A-18 — facet: test-coverage

You review ONE facet of card A-18. You do not fix anything; you do not commit.

## The card
## Story

As a Redis user with binary keys, I want the tree and commands to handle them, so that one odd key does not break browsing.

## Scope

- keys and arguments carried as bytes and shown escaped; `\xHH` arguments typeable; `#` comment lines skipped

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: a binary key does not fail the tree scan and shows escaped
- [ ] `GET "\xff\xfe"` works
- [ ] `# comment` + `PING` runs PING


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# A-18 review — test-coverage (r1)

Unit tests pass (14 + others); live tests are `#[ignore]` and were not run.

- src/engine/mod.rs:168 `check_kv_script` — changed to `words(&args)` and skips `is_comment` lines, but no test covers it. Criterion 3 (`# comment` + `PING`) is only tested in the live worker test, which goes through `worker::execute`, not the engine gate. A regression there (comment line parsed as command `#`, refused on a read-only profile before it reaches the worker) is caught by nothing offline. Add a unit test: `check_kv_script("# c\nPING")` is Ok, `"# c\nSET a b"` is refused, and a script with `GET "\xff"` is Ok (the lossy-words path).
- src/kv/command.rs:28 `is_comment` — no unit test (leading whitespace `  # x`, `#` alone, `PING # not a comment` false). Pure helper; cheap to cover.
- src/kv/worker.rs:705 `glob_escape` — now byte-based, signature changed, still no unit test. Only the live test `a_prefix_holding_a_glob_character...` covers it. Add: `*?[]\` escaped, non-UTF-8 byte `0xff` passes through unchanged. This is the piece that makes a binary folder prefix match.
- src/kv/worker.rs:660 `usage_of` — now escapes the key, but the test passes only ASCII `b"a"`. A binary key (`&[0xff]`) → `key == "\\xff"` is not asserted; the analyse path (Criterion 1, "does not fail the tree scan") has no binary coverage, live or unit. Add one assertion.
- tests/live_redis.rs:946 — binary-key live test only covers a key whose escape is unambiguous. Missing the literal-backslash case (key text `a\xff` typed as bytes vs. the key `a` + 0xff) — covered offline by the round trip, so low severity.
- src/kv/command.rs `escaped_bytes_round_trip_through_unescape` — good, but the non-UTF-8 fallback branch of `unescape` (`_ => name.as_bytes()`, e.g. a prefix with a lone `"` or unterminated escape) is untested. A prefix like `a"b` must stand for itself; breaking that silently lists the wrong folder.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
