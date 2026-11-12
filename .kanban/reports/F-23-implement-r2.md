# F-23 implement r2 (review rework)

## Changed
- `src/model/schema_diff.rs`: `compare` is now a cheap pass (no line diffs, no per-line allocation); `Difference` holds positions and `Difference::lines(left, right, ignore_whitespace)` diffs one object on demand. Keys are `Cow`. Tests: kept-line-between-changes and insertion fixtures (LCS), limit fallback fixture that shares lines.
- `src/ui/schema_compare.rs`: compare runs on a thread (`std::thread::spawn` + `mpsc`, repaint on answer; a newer run drops the older answer), also on the whitespace toggle; selected diff computed on click; `open` and three constants private; `start` takes both ids before mutating; one connection lookup in `pick_side`; status shows a failure before "Reading…". Window tests: replaced read dropped, marks/counts/"No differences".
- `src/ui/app/tests/schema_compare.rs`: two connections (TST/ACC style), reads land on own worker, answer lands on its side (`◀`), closed connection -> "not connected", failed read.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

## Left open
- `architecture.md` signatures for F-23 are for the overseer (review finding, not code).

KANBAN-DONE F-23
