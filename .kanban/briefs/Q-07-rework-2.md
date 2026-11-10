# Q-07 — Sort model: value kinds and a sorted row order

You implement card Q-07 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-07-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/model/sort.rs` as in the architecture.

## Constraints
- Return `Vec<u32>` of row indices; never move or copy cell text.
- Number: parse each cell once into a key (`f64`) before sorting; do not parse inside the comparator.
- Text: compare without allocating per comparison (iterate `chars().flat_map(char::to_lowercase)`).
- Descending must stay stable for equal keys (do not reverse a stable ascending sort).

## Pointers
- `src/model/result.rs` (`ResultSet`, `cell`), `examples/bench_ingest.rs` (release timing style).

## Boundaries
`src/model/sort.rs`, `src/model/mod.rs`.

## Acceptance criteria
- [ ] `value_kind`: `int`, `bigint`, `smallint`, `tinyint`, `decimal(10,2)`, `numeric`, `float`, `real`, `money`, `smallmoney` → Number; `char(10)`, `varchar(max)`, `nvarchar`, `nchar`, `text`, `ntext`, `xml`, `sysname` → Text; `date`, `datetime`, `datetime2(7)`, `smalldatetime`, `time`, `datetimeoffset` → Date; `bit` → Bit; `uniqueidentifier`, `varbinary` → Other; case-insensitive
- [ ] Number sorts numerically (`9` before `10`, `-2` before `1`, `1.5` between); a cell that does not parse sorts after every number
- [ ] Text compares ignoring case (`apple` before `Banana`); Date, Bit and Other compare the text
- [ ] NULL first ascending, last descending; equal values keep their original order (stable) in both directions
- [ ] 1 000 000 rows of one Number column sort in under 1 s in a release-mode check (`#[ignore]` test or the bench example, reported in the card)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Q-07 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/model/sort.rs` and one `pub mod sort;` line in `src/model/mod.rs`. Public signatures (`ValueKind`, `value_kind`, `sort_order`) match `.kanban/architecture.md`. `cargo fmt --check`, `clippy -D warnings` and the 8 sort tests pass. The release `#[ignore]` check passes (1M rows in about 0.05 s test time). No threading, traits or generics were added.

## Findings

- src/model/sort.rs:70 (`keys_of`) with :91 (`compare`) — `str::parse::<f64>` accepts `"NaN"`, `"inf"` and `"infinity"`. A NaN becomes `Key::Number(NaN)` and `partial_cmp(..).unwrap_or(Equal)` makes NaN "equal" to everything. That is not a total order, and Rust's `sort_by` may panic ("user-provided comparison function does not correctly implement a total order") or return an inconsistent order. A Number column cell reading `NaN` (a float column through a cast or a user query) would crash the UI thread. Fix: use `f64::total_cmp`, or treat non-finite parses as `Key::Text` (unparseable, so after every number). Add a test with `"NaN"` and `"inf"`.

- src/model/sort.rs:96 — Text folding runs `chars().flat_map(char::to_lowercase)` inside every comparison, about n·log n times for a Text column. This meets the card (the 1 s criterion covers Number only) and is not a defect. Precomputing lowercase keys would allocate per row. No change needed.

## Notes (not findings)

- Unparseable Number cells sort after every number ascending and first descending. That is the mirror of the card's "after every number" wording, and it is consistent with NULL.





### code-guidelines
# Q-07 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (624 pass) all clean. No `#[allow]`, no dead code.

Findings:

- src/model/sort.rs:~88 (`compare`, Number/Number arm) — `x.partial_cmp(y).unwrap_or(Ordering::Equal)` — `f64::parse` accepts `"nan"`, `"NaN"`, `"inf"`; NaN then compares Equal to everything, which is not a total order. `sort_by` may panic ("does not correctly implement a total order", Rust ≥1.81) or give arbitrary order. Use `x.total_cmp(y)` (no fallback branch), or turn NaN into `Key::Text` in `keys_of`.
- src/model/sort.rs:~52 (`sort_order`) — `keys[(*a) as usize]` — needless parentheses/deref noise; write `keys[*a as usize]`. Also the `if descending { ordering.reverse() } else { ordering }` can be `if descending { ordering.reverse() } else …` kept, but `compare(..)` could take the pair swapped (`let (a, b) = if descending {(b, a)} else {(a, b)}`) — taste, skip.
- src/model/sort.rs:~64 (`Key::Text` doc) — "compared ignoring case in a Text column, as it is in any other" — wrong: only a Text column folds case (the tests say so). Doc misstates behaviour; fix to "Cell text: folded to lower case in a Text column, byte order otherwise; also the unparseable cells of a Number column".
- src/model/sort.rs:~99 (`compare`) — `kind` is re-checked on every comparison (~20M per million rows) and threaded through `compare` only to pick fold vs byte order. Minor hot-path cost, correct as is; optional: encode the choice in the key (e.g. `Key::Folded(&str)` vs `Key::Text(&str)`) so `compare` needs no `kind`. Taste, not a defect.
- src/model/sort.rs:~28 (`value_kind`) — `to_ascii_lowercase()` allocates a `String` per call; not hot (once per column) but `match` on `eq_ignore_ascii_case` or lowercasing only the short prefix is avoidable. Taste.

Only the first finding is a real defect (possible panic / wrong order on `nan`/`inf` text in a Number column); the rest are doc accuracy and taste.




