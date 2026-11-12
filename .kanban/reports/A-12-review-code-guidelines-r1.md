# A-12 review: code-guidelines (r1)

fmt, clippy -D warnings, tests: clean. No `#[allow]`, no dead code (`MAX_BINARY_BYTES` fully removed).

Findings:
- src/model/cell.rs:51 — doc says exponent "below 1e-5"; Rust Debug switches at < 1e-4 (and >= 1e16) — comment slightly wrong; say "past 1e16 or below 1e-4". Taste-level.
- src/model/cell.rs:55 — `out.ends_with(".0") && out.len() > start + 2` is correct (guards against an earlier buffer ending in ".0") but fragile; `ends_with` on the whole buffer plus length arithmetic could be a single check on `out[start..]`. Taste-level.

No real defects.

VERDICT: accept

KANBAN-DONE A-12
