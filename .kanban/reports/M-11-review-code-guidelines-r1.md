# M-11 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (2345d29, `src/ui/connect.rs` only).
Checks: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` green (61 passed, 1 ignored). No `#[allow]`, no `unwrap`/`expect` outside tests, public signatures match `.kanban/architecture.md`.

## Findings (all minor, non-blocking)

- `src/ui/connect.rs:53,66,98` — `let mut port = self.cfg.port; … self.cfg.port = port;` round-trip is needless: the closure already borrows `self.cfg` fields disjointly (edition 2024), so `DragValue::new(&mut self.cfg.port)` works directly. Extra state to keep in sync for nothing.
- `src/ui/connect.rs:101-102` — `self.database.trim()` computed twice; bind `let database = self.database.trim();` once. Readability, not performance (runs only on press).
- `src/ui/connect.rs:51` — doc of `show` says "otherwise the reason", which reads as if the reason is returned; it returns `None` and draws the reason. Say "otherwise `None`, with the reason shown in red".
- `src/ui/connect.rs:30,101` — private `database` buffer shadows the public `cfg.database`: a caller that sets `form.cfg.database = Some(..)` sees an empty box and loses the value on the next submit. Either seed the buffer from `cfg.database` in `show`, or document on `cfg` that `database` is overwritten from the text box on submit.
- `src/ui/connect.rs:216` — `egui::__run_test_ui` is a `#[doc(hidden)]` internal egui helper; it can vanish in any release. Acceptable while egui is pinned `=0.37.0`, but `egui::Context::default().run(..)` with a `CentralPanel` is the public equivalent.

VERDICT: accept

KANBAN-DONE M-11
