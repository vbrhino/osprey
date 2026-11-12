# Review brief F-04 — facet: code-guidelines

You review ONE facet of card F-04. You do not fix anything; you do not commit.

## The card
## Story

As a Redis user, I want slow commands, clients and command stats as tables, so that I find what loads the cache.

## Scope

- `diagnostics/redis/{slowlog,clients,commandstats,config}.redis`
- `src/kv/reply.rs`: shapes for `SLOWLOG GET`, `CLIENT LIST`, `INFO commandstats`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] slow log: id, time, duration µs, command, client; `CLIENT LIST` → one row per client with its `key=value` fields as columns; `INFO commandstats` → command, calls, usec, usec per call
- [ ] the slow-log threshold (`CONFIG GET slowlog-log-slower-than`) is a second set
- [ ] runs on a read-only profile without override; live test on 16379


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-04 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: clean.

- src/kv/reply.rs:~262 `write_utc` — hand-rolled civil-from-days (magic 719_468/146_097…) while `chrono` is already a dependency (`ui/history.rs:203` uses `DateTime::from_timestamp_millis`). Use `chrono::DateTime::from_timestamp(seconds, 0)` + `format("%Y-%m-%d %H:%M:%S")` inside the cell closure; deletes ~20 lines of error-prone date math. Its `-> bool` is always `true` (dead return); an out-of-range stamp should give NULL, which chrono's `Option` gives for free.
- src/kv/reply.rs slowlog `client` closure — two `String::new()` allocations per row, then a copy via `push_str`. Write straight into `out` (`write_value(out, addr)`, then the name into a reused/borrowed buffer or only when non-empty); per-row allocation on a 128-row hot-ish path is needless.
- src/kv/reply.rs slowlog `parts` — `match … { Value::Array(parts) => parts, _ => &[] }` and `seconds` match: use `let Value::Array(parts) = entry else { &[] }`-style or `if let`; minor.
- src/kv/reply.rs:15-18 and src/engine/mod.rs:112 — doc comments not wrapped (>100 cols; rustfmt does not reflow comments). Rewrap.
- src/kv/worker.rs:438 and src/engine/mod.rs `check_kv_script` — `#`-comment skipping duplicated in two places; a comment predicate shared with `parse_line` would keep gate and executor from drifting.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
