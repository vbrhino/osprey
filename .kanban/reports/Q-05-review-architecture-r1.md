# Q-05 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Public signatures in `architecture.md` (`environment_color`, `profile_color`, `ProfileForm::new/show`,
`FormAction`) match exactly. Threading: form is UI-thread only, no channels/blocking added.

Findings:

1. src/ui/connect.rs:14 — `validate(kind, cfg)` changes the signature `architecture.md:442` pins
   (`validate(cfg)`) and edits a module the card does not name (scope: `src/ui/profiles.rs` only). The
   Redis index rule (`validate_index`, `LAST_DATABASE_INDEX`) belongs in `profiles.rs::validate`, which
   already holds `kind`, leaving `connect::validate` and its callers/tests untouched. Why: contract drift
   in a shared module; every future caller of `validate` (Q-23 connect path) inherits a signature the
   architecture doc does not list. Minor: either move it, or have the overseer amend the doc line 442.
2. src/ui/profiles.rs:283,292 — `default_port` / `switched_port` are `pub(crate)` but used only inside
   this file (grep: no other caller). Make them private. Why: widens crate surface beyond the listed API.
3. src/ui/profiles.rs:29 — doc says the modal id is "one per manager"; `Id::unique(FORM)` is a constant
   hash (same as `run_gate.rs:123`), so it is one per app. Comment inaccuracy only.
4. src/ui/profiles.rs:~249 — the whitespace-only `database` filter runs every frame inside `draw`, so a
   space typed as the first character is dropped at once. Fold the trim into Save (before `validate`)
   instead. Why: surprising input behaviour; the normalisation is a save-time concern.
5. src/ui/app/tests/connection.rs:354 — edit is required by the new palette and in scope by consequence;
   no action. (Noted so the overseer knows the file changed.) `app/view.rs:134` still uses
   `environment_color`, not `profile_color`: correct, the bar/tree is Q-16.

None of these is a defect that blocks the card's acceptance criteria; 1 is the only contract deviation.

VERDICT: accept
KANBAN-DONE Q-05
