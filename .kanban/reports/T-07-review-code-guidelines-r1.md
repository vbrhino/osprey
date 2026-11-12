# T-07 review: code-guidelines r1

fmt and clippy (-D warnings) clean. No `#[allow]`, no dead code, no new clones/allocations; the move is verbatim.

- src/ai/runner.rs:98 — second `struct Uplink` (and `AiHandle` at :67) remains in the crate. The AC says "one `struct Uplink`". It differs (AiEvent, no `cancel`), so folding it in needs a generic Uplink. Overseer should decide whether the AC means engines only. Not a guideline defect.
- src/engine/mod.rs:28-31 — `pub(crate)` on every Uplink field and on `send` is the minimum needed across modules; fine.

VERDICT: accept

KANBAN-DONE T-07
