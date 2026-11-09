# M-04 review — test-coverage, round 3

Diff judged: `437ebde..3fe1c3e` (src/model/cell.rs). fmt, clippy, 24 tests: green.

## Round-2 finding

Fixed. The datetime2/time/datetimeoffset tests now assert exactly `scale` digits: `.1234500`, `.120` at scale 3, no point at scale 0, `.5` at scale 1, and `.0500000`/`.0000001`/`.0000000` at scale 7. The trimming expectations are gone.

I checked the fix's new code by mutating a scratch copy. These mutants are killed:
- numeric sign dropped on a fractional value
- numeric fraction width set to 0
- datetime rounding removed (`.007` case)
- scale-0 guard
- `increments % unit` removed
- fraction width set to 0

## New defect introduced by the fix

- src/model/cell.rs:86 (`write_numeric`, scale-0 branch `"{sign}{whole}"`) — the fix rewrote this branch to rebuild the sign by hand from `unsigned_abs()`, and the only scale-0 test value is positive (`123`, :322). Mutant `write!(out, "{whole}")` (sign dropped) passes all tests. In production, `-123` in a `decimal(p,0)` column would show as `123`: a silent wrong value in the grid. Add `(Numeric::new_with_scale(-123, 0), "-123")` to `numeric_keeps_the_stored_scale`.

VERDICT: rework

KANBAN-DONE M-04
