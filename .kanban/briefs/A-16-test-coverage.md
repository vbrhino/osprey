# Review brief A-16 — facet: test-coverage

You review ONE facet of card A-16. You do not fix anything; you do not commit.

## The card
## Story

As a user pasting from Kibana, I want what works there to work here, so that I do not rewrite requests.

## Scope

- path percent-encoded as UTF-8; `"""` triple-quoted strings and indented request lines accepted; index counts from one call; per-request timeout setting and cancel that aborts the socket

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `GET /индекс/_search` reaches the index name intact (create a test index)
- [ ] test: a body with `"""multi
line"""` parses
- [ ] test: `  GET /_cat/health` is a request line
- [ ] test: list_indices sends one count request for N indices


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

# A-16 review: test-coverage r1

`cargo test -q` passes. Findings:

- src/es/worker.rs:573 (`encode_non_ascii`) — only exercised by the `#[ignore]` live test. A regression (e.g. encoding in `send` removed, or `%` / ASCII bytes double-encoded) passes the default suite. Add a mock-server test that runs `GET /индекс/_search` and asserts the request line is `GET /%D0%B8%D0%BD%D0%B4%D0%B5%D0%BA%D1%81/_search HTTP/1.1`, plus a case that `/a%20b?x=1` stays untouched.
- src/es/worker.rs:~1136 — the list_indices test checks the request line but not the body. `size` = N (the `limit`) is what makes one call cover N indices; hardcoding the default 10 would pass and truncate counts for >10 indices. Assert the body contains `"size":2` (and `_index` terms).
- src/es/worker.rs `top_level_docs` — `limit == 0` early return (no request when no indices are listed) is untested; a regression would send a `size:0` terms agg for an empty cluster.
- src/es/console.rs `quoted_literals` / `literal_open_after` — the single test covers one happy path. Untested edge cases where the two diverge or break the parse:
  - unterminated `"""` (must not swallow later requests silently or panic; define the result);
  - `"""` inside a normal JSON string (`"a\"\"\"b"`, `"x\"\"\"y"`), which `literal_open_after` counts but `quoted_literals` skips;
  - two literals on one line;
  - a literal containing `"` or `\` (JSON escaping through `serde_json::to_string`);
  - a literal at body start/end, and `"""` on a request's first body line.
  The line-parity scan and the byte scan are separate implementations of the same state; a mismatch splits or merges requests. Add 2–3 small tests.
- src/es/console.rs, the triple-quote test — the AC example `"""multi\nline"""` (plain, no request-like or comment-like line inside) is covered only indirectly via the combined test. Acceptable, but a minimal AC-shaped test would pin it separately from the "GET inside literal" behaviour.
- src/es/console.rs, the indented-line test — missing the opposite edge: a body line that starts with a method word and is indented, inside JSON (`{"a":\n  GET /x}` is not valid JSON anyway), and an indented comment (`  # c`). Check that `  # c` is still a comment; the old column-0 rule is gone and no test pins the interaction.
- Scope items "per-request timeout setting and cancel that aborts the socket" have no code or tests in this diff. They are not named in the acceptance criteria, so not a defect here; noted for completeness.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
