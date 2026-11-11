# R-20 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/model/sort.rs` (in scope). No signature, module, Cargo or threading change; `Key`/`keys_of`/`compare` are private. fmt, clippy `-D warnings`, full `cargo test` pass (885).

Findings:
- none actionable. `Cow` + two small private fns is the minimal form of the AC; no new trait/generic/abstraction.

Notes (no action):
- `compare_folded` still lowercases ASCII bytes per comparison; allocation-free as the AC allows. Ordering matches the old char-wise fold because UTF-8 byte order equals code-point order.

VERDICT: accept
KANBAN-DONE R-20
