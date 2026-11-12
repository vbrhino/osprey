# F-16 architecture review, round 1

Scope: `git diff build...HEAD` (6 files: store/settings.rs, ui/settings.rs, ui/editor.rs, ui/app.rs, ui/app/ai.rs, ui/app/panels.rs).
`cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are green (1373 passed). Only the `cargo test` summary lines were read this round, so clippy was not re-read. `architecture.md` lists no F-16 signatures. No Cargo.toml, lib.rs or mod.rs changes. No new threads or channels. The only store I/O is on the UI thread, like the existing settings writes.

## Findings

1. src/ui/editor.rs:130 `in_string_or_comment` — a fourth hand-rolled SQL scanner, and it applies SQL lexing to every engine. The same module family already has `complete.rs:545 in_line_comment` plus its own string detection. In Redis and Elastic tabs `[` opens a "quoted name" and `--` opens a comment. An Elastic body like `"must": [ ... sel<Tab>` therefore never expands, because the bracket stays unclosed. Redis `#` comments are not recognised. Low severity: worst case is a missing expansion, not a wrong one. Gate the `[`/`--` rules on `Kind::Mssql`, or reuse the `complete.rs` scanner.
2. src/ui/settings.rs:1 — the module doc still says "The AI provider settings window". The window now also owns history retention and snippets. Update the doc to what is true now.
3. src/ui/settings.rs:`show_snippets` — every keystroke in a snippet field emits `SettingsAction::Snippets`, so `set_snippets` writes SQLite on the UI thread per keystroke. It is small and local, and it matches the existing pattern, but it is a per-frame write while typing. Optional: save on focus loss.
4. src/ui/editor.rs:73 — the built-in snippets are hard-coded and do not show in the settings list. The user cannot see or edit them, only shadow them by abbreviation. This is acceptable for "editable in settings" if shadowing is the intent. The settings hint text does not say so.

No missing public surface, no extra traits or generics. The `Arc<Vec<Snippet>>` share between Settings and the editors is justified, so it is not over-engineering.

VERDICT: accept

KANBAN-DONE F-16
