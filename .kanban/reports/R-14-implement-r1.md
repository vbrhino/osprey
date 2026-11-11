# R-14 — implement report (r1)

## Changed files

- `src/es/readonly.rs` (new, 464 lines): `pub fn check_read_only(req: &EsRequest) -> Result<(), Refused>`
  plus the three allow lists and 10 tests.
- `src/es/mod.rs`: one line, `pub mod readonly;`.

Nothing else touched; `Cargo.toml` unchanged.

## How the gate works

Normalise, then judge, fail closed:

1. `?query` split off the raw path; the path part is percent-decoded (`%XX`; a non-hex escape or a
   result that is not UTF-8 is refused).
2. Segments: empty ones dropped, so `//` collapses and a trailing `/` goes; a `..` segment is refused.
3. Method outside GET/HEAD/POST → refused (`PUT /orders/_doc can change data`).
4. A `scroll` parameter (name percent-decoded) → refused.
5. Endpoint = the segments from the first one starting with `_`; everything before it (index names,
   `shop-*`, comma lists) is free. Matching is exact per endpoint, never a prefix, so `_search/scroll`,
   `_sql/close` and `_query/async` do not ride in through `_search`, `_sql`, `_query`. Entries ending
   in `/` take the part after them (`_explain/1`, `_termvectors/1`).
6. Lists: `READ_ANY` (GET/HEAD/POST, 19 entries), `READ_FAMILY` (25 first segments, GET/HEAD only),
   `READ_BY_GET_OR_HEAD` (`_security/_authenticate`). A path with no `_` segment (root, `/orders`) is
   GET/HEAD only.

Every refusal names method and endpoint: `read-only connection: POST /orders/_doc is read with GET or
HEAD`, `… GET /orders/_bulk is not on the read-only list` (the last from `GET /orders/%5Fbulk`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no diff, clippy no warnings, `cargo test -q` → 871 passed, 0 failed, 5 ignored (lib) plus
2 passed in `tests/`; 59 integration tests `#[ignore]`d.

Mutation check for the third acceptance criterion: each of the 45 allow-list entries removed one at a
time, `cargo test -q --lib es::readonly` after each — all 45 killed, no survivors.

## Notes for review

- The first `cargo test -q` in this worktree ran a **stale** lib test binary from the shared target dir
  (`/Users/rhino/.cache/mssql-ui-target`): 856 tests, none of them `es::*` — neither R-13's console
  tests nor these. After `touch src/lib.rs src/es/*.rs` the binary rebuilt to 871 tests. Anyone reading
  a "green" count from this worktree before this commit saw the es module missing; the count now is 871.
- Endpoint matching is case-sensitive (`GET /_SEARCH` is refused): Elasticsearch is, and refusing is the
  closed side.
- The `scroll` parameter name is matched exactly after percent-decoding: `?scr%6Fll=1m` is refused,
  `?SCROLL=1m` is not (Elasticsearch ignores a parameter of that name, so no scroll context is created).
  If the reviewer wants the stricter reading of "any request with a `scroll` query parameter", make the
  name comparison case-insensitive — one line, `a_scroll_parameter_keeps_a_context_on_the_server` covers it.

## Open

Nothing in scope left open. Not in this card's boundaries (left to R-16 / the engine card):
`Kind::check_read_only` for `Kind::Elastic` wiring this into the run gate, and the worker calling it
per request before sending.

KANBAN-DONE R-14
