# Y-14 review — code-guidelines (r1)

fmt, clippy `--all-targets -D warnings`: clean. No `static`, `Mutex`, `PoisonError` left in tests/transfer.rs.

- src/ui/app/tests/transfer.rs:299 — `let picked = file.clone();` — `file` is not used after the closure in `import_into_vault`; move `file` into the closure instead of cloning (needless allocation). Inside the `Fn` closure the `picked.clone()` stays.
- src/ui/app/transfer.rs:35 vs :41 — `save_file` uses alias `SaveFile`, `open_file` spells `Box<dyn Fn() -> Option<PathBuf>>` inline — inconsistent; alias both or neither (taste, minor).

VERDICT: accept

KANBAN-DONE Y-14
