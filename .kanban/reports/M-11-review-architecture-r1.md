# M-11 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/connect.rs`. No `Cargo.toml`, `mod.rs` or other module changes. `validate`, `ConnectForm::new` and `ConnectForm::show` match the signatures in `architecture.md`. UI-only code: it does not block, has no channels and has no shared state. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are green (61 passed).

## Findings

- `src/ui/connect.rs:29-30, 101-102`: `ConnectForm` gets a private third field, `database: String`, which `architecture.md:150` does not list. The fixed shape is `pub struct ConnectForm { pub cfg: ConnConfig, pub error: Option<String> }`. Where the spec wants private state it says so (`Editor { pub text, /* private: selection */ }`); here it doesn't.
  - **Why it matters:** the database text now lives in two places. `cfg.database` is public, but the text box never reads it.
  - **Example:** if the caller (M-13, or code that prefills the form) sets `form.cfg.database = Some("x")`, the box stays empty. The next Connect then silently overwrites it with `None`.
  - **Second effect:** code outside the module can no longer build the struct with a literal.
  - **Fix:** drop the field. In `show`, use a frame-local buffer: `let mut db = self.cfg.database.clone().unwrap_or_default();`. After the grid, write it back: `self.cfg.database = (!db.trim().is_empty()).then(|| db.trim().to_owned());`. This keeps `cfg` as the single source of truth and still gives `None` for an empty field.
  - **Note on trimming:** if trimming on every frame bothers the cursor, store it untrimmed and trim only in the submit branch.
- `src/ui/connect.rs:216` (minor, no rework on its own): the test calls `egui::__run_test_ui`. This is a `#[doc(hidden)]` internal helper with no stability promise, so an egui bump can break the build. Prefer a public route, e.g. `egui::Context::default().run(..)` with `egui::CentralPanel`, or drop this test, since the behaviour it covers is overseer-checked UI.

VERDICT: rework
KANBAN-DONE M-11
