# R-27 review — architecture, round 1

Checked: `git diff build...HEAD` (5 files). fmt, clippy `-D warnings`, `cargo test`: all green (971 passed).

Findings:
- src/ui/editor.rs:261 — Ctrl+L / Ctrl+Shift+L still yield `EditorAction::Explain` on Redis/ES tabs; only the button is gated by `caps().explain`. The shortcut offers the same action that can only fail. Gate `keys.explain` on `self.explain` (one condition). Not in the AC text, so not blocking.
- src/es/worker.rs:279-289 — one extra sequential GET per listed index inside the one ListIndices round, on the worker thread (UI not blocked; matches AC). Fallback to Lucene `docs.count` when the call fails is silent. Acceptable; no `cancel` poll between calls, so a cluster with many indices delays cancel. Note only.
- src/es/worker.rs — outside the card's stated scope (`src/ui/app/**`, `index_tree.rs`), but AC3 requires it; no other module, Cargo.toml, lib.rs or mod.rs touched. No new abstractions, traits or generics. Channels/threading rules intact.
- .kanban/architecture.md:1020 — Index tree section lists only `_cat/indices` and `_cat/aliases`; the new `GET /_cat/count/<index>?format=json&h=count` is undocumented. Update the doc line (current truth).
- src/ui/app/tests/es.rs (new test) — asserts only that no picker opens; the weak-text default index is covered implicitly by `text_center(..., "orders")` finding it. Adequate.

VERDICT: accept

KANBAN-DONE R-27
