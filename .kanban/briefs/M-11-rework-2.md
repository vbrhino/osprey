# M-11 — Connection form

You implement card M-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `validate` and `ConnectForm` in `src/ui/connect.rs` exactly as in `.kanban/architecture.md`.
Acceptance criteria in the card; `validate` and `new` need tests, `show` is exempt.

## Constraints
- Private field `database: String` holds the text box; on submit, empty → `None`, else `Some(trimmed)`.
- Layout: `egui::Grid::new("connect").num_columns(2)`; port via `egui::DragValue::new(&mut port).range(1..=65535)`;
  password `egui::TextEdit::singleline(..).password(true)`; two checkboxes; a `Connect` button.
- `impl Default` delegating to `new`.

## Pointers
- `src/conn/config.rs` (done). `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/widgets/` for widget APIs.

## Boundaries
Only `src/ui/connect.rs`.

## Acceptance criteria
- [ ] `validate` rejects an empty or whitespace-only host, port 0, and an empty user, each with its own message
- [ ] `validate` accepts an empty password
- [ ] `ConnectForm::new()` defaults: host `localhost`, port 1433, user `sa`, trust_cert and encrypt on
- [ ] the Connect button returns `Some(cfg)` only when `validate` passes, else shows the error in red (checked by the overseer)
- [ ] an empty database field gives `database: None`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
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




### test-coverage
# M-11 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/ui/connect.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are clean; 7 tests in `ui::connect` pass.

## Coverage per acceptance criterion

| AC | Test | Fails on a plausible bug? |
|---|---|---|
| blank/whitespace host, port 0, blank user, each with its own message | `a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected` | yes (missing trim, missing check, swapped message) |
| empty password accepted | `an_empty_password_is_accepted` | yes |
| `new()` defaults | `new_starts_from_the_local_defaults`, `default_builds_the_same_form_as_new` | yes |
| Connect returns `Some` only when valid, error in red | overseer; `no_press_submits_nothing` covers the no-press frame | yes |
| empty database field gives `database: None` | **none** | — |

## Findings

- `src/ui/connect.rs:101` — the AC "an empty database field gives `database: None`" has no test. The mapping (empty or whitespace → `None`, otherwise trimmed `Some`) sits inline in `show`, which is exempt, so nothing would fail if it were dropped (`Some("")` reaching the driver), lost its `trim` (`"  "` → `Some("  ")`), or stopped trimming the kept value. It is pure logic, not drawing: extract it, e.g. `fn database_from(text: &str) -> Option<String>`, and test `""`, `"  "` → `None` and `" db "` → `Some("db")`.
- `src/ui/connect.rs:216` — `egui::__run_test_ui` is egui's hidden doc-test helper. It is not public API, so an egui upgrade can remove or change it and break this test for reasons unrelated to the form. This is minor and does not block on its own; once the database helper is extracted, consider whether `no_press_submits_nothing` is still worth that dependency.




### overseer ruling (binding; the private `database` field was the overseer's own brief, now withdrawn)
Drop the private `database: String` field. Edit `cfg.database` directly: each frame
`let mut db = self.cfg.database.clone().unwrap_or_default();` show it in a single-line text box, and when it
`.changed()` set `self.cfg.database = (!db.is_empty()).then_some(db)`. On submit trim it (`Some("")` after trim → `None`).
