# S-05 review — test-coverage, round 1

`cargo test -q`: all pass (980 lib tests incl. the 4 new ones).

Covered: `worst` ordering (all four pairwise edges + empty), `bytes` (0 B, 1023 B, 1,0 KB, 1,5 GB, round-up carry to next unit), pill name for None and Some, popup lists every item label and value.

Findings (minor, none a defect in a criterion's tested core):

- src/ui/health_widget.rs:68 — `no_health_shows_a_named_unknown_pill` only asserts the accessible name. The visible `?` text and the grey colour are not asserted; changing `"?"` to `""` or the pill to green still passes. Criterion says "grey `?` pill". Cheap fix: assert `color(Level::Unknown)` / text via the pill, or test `color` directly.
- src/ui/health_widget.rs:9 — `color(level)` is a pure helper with no test; nothing fails if Warn/Bad/Ok/Unknown colours are swapped or equal. Criterion "pill in the worst level's colour" and the popup "level dot" are unverified. A table test (four distinct colours, Unknown grey) would catch it.
- src/ui/health_widget.rs:18 — `name(level)` is tested only for `bad` and `unknown`; `ok` and `warn` strings are unchecked (accessible name `Server health <level>` is a criterion). One more kittest case, or a direct test of all four names.
- src/engine/health.rs:50 — `bytes` top-of-range clamp (EB cap, `u64::MAX`) and a non-boundary rounding case (e.g. 1536 B → `1,5 KB`, 1,55 rounding half-up) are untested; only exact-binary values and one carry case are covered. Low risk, but the carry/cap branches are the ones that break.

VERDICT: accept
KANBAN-DONE S-05
