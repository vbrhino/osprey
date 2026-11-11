# F-09 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/app/plan_file.rs:60,63 — `PlanFiles.documents` is never pruned when a tab closes (`Tabs::close` knows nothing of it) — every closed tab keeps its showplan XML for the app's life; remove entries on close (or key the bytes on the tab itself).
- src/ui/app/plan_file.rs:~137 — `save_plan_to` clones all documents (`.cloned().unwrap_or_default()`) just to loop — needless copy of potentially large XML; borrow, collect the first error, then set `plan_error` after the loop.
- src/ui/app/plan_file.rs:~186-203 — `decode` copies the input again (`rest.to_vec()`, `bytes.to_vec()`) before `String::from_utf8`; use `std::str::from_utf8(..).map(str::to_owned)` / return `Cow<str>` (the buffer is then copied once, not twice). Also `as_chunks::<2>().0` silently drops a trailing odd byte of a UTF-16 file; reject it instead.
- src/ui/app.rs:~784 — `xml.iter().map(|d| d.as_bytes().to_vec()).collect()` allocates a second copy of every document per Plan event; hand `keep` the strings (or `into_bytes` where `xml` is owned).
- src/ui/app/plan_file.rs:20-24,31-48 — `Dialog` doc says "a test replaces them" but no test does (tests call `open_plan_file`/`save_plan_to` directly); `open_plan_dialog`/`save_plan_dialog` and the replaceable fn pointers are untested indirection. Fix the comment or add the test.
- src/ui/app/view.rs:162 — `show_menu` is added without a blank line before its doc comment (follows the file's local style, but diverges from the rest of the impl) — nit.

VERDICT: rework
KANBAN-DONE F-09
