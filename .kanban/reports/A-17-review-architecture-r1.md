# A-17 review — architecture, round 1

Scope: only `src/ui/run_gate.rs` changed; public signatures (`decide`, `ConfirmDialog`) untouched; no other module, Cargo.toml or mod.rs touched. Threading unaffected (pure UI draw). fmt/clippy clean, tests pass.

Findings:
- src/ui/run_gate.rs:~100 (`counts`) — shows lines + batches, but the card scope names "batch and statement counts"; no statement count exists — AC "the counts are shown" is only half met. Needs a statement count (e.g. from the lexer in `sql::lex`/`readonly`) without a new public API beyond what architecture.md lists, or an explicit decision to drop it.
- src/ui/run_gate.rs:~100,166 — `counts(&self.sql)` runs the full batch splitter every frame while the dialog is open; compute once in `ConfirmDialog::new` (private field) — a large script re-lexed at 60 fps in the UI thread.
- src/ui/run_gate.rs:~110 (`plural`) — string-matching on the noun ("batch" => "es") is a mini-abstraction for two nouns; inline the two format strings or write "lines: N, batches: M" and drop the helper.
- src/ui/run_gate.rs:~101 — `split_batches(...).len()` counts `GO n` repetitions and drops empty batches, so the number is "batches that run", not "batches in the script"; fine if intended, but undocumented in the doc comment.

VERDICT: rework
KANBAN-DONE A-17
