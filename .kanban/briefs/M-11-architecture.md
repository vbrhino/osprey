# Review brief M-11 — facet: architecture

You review ONE facet of card M-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a small form for host, port, database, user and password, so that I can connect without writing a connection string.

## Scope

- `src/ui/connect.rs`: `validate`, `ConnectForm`, tests for `validate`

## Out of scope

- saving connections
- testing the connection from the form

## Acceptance criteria

- [ ] `validate` rejects an empty or whitespace-only host, port 0, and an empty user, each with its own message
- [ ] `validate` accepts an empty password
- [ ] `ConnectForm::new()` defaults: host `localhost`, port 1433, user `sa`, trust_cert and encrypt on
- [ ] the Connect button returns `Some(cfg)` only when `validate` passes, else shows the error in red (checked by the overseer)
- [ ] an empty database field gives `database: None`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
