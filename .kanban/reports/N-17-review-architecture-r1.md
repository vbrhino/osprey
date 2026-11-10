# N-17 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/profiles.rs` (+490). `ui/mod.rs` already had `pub mod profiles;`. No `Cargo.toml`, no other module. Public signatures (`ProfileAction`, `ProfileManager::{new,set_profiles,set_error,show}`, `grouped`, `environment_color`) match `architecture.md` exactly. No threads, no blocking, no store/keychain calls: pure UI state, as specified. `cargo fmt --check && cargo clippy --all-targets -D warnings && cargo test -q`: green.

## Findings

- `src/ui/profiles.rs:17` — `#[derive(Clone, Debug, PartialEq)]` on `ProfileAction` derives a `Debug` that prints `Save { password: Some("…") }` in clear text. — `architecture.md` (Local store) requires that no panic, log or `{:?}` leaks a password; `ConnConfig` hand-writes its `Debug` for exactly this reason (`conn/config.rs:6`). The spec declares `ProfileAction` with no derives, and nothing in this card (tests included) uses `Debug`/`Clone`/`PartialEq` on it, so the derive adds a leak path for N-19 (`app.rs`) to step into with a `{:?}` or an `assert_eq!` failure message. Fix: drop the derives, or hand-write `Debug` redacting `password` as `ConnConfig` does.
- `src/ui/profiles.rs:146-151` (minor, non-blocking) — `Delete` stays enabled while a form is open and `open_form(true)` replaces it, silently discarding an unsaved `New`/`Edit`. `Edit`/`New` are disabled while a form is open; `Delete` is not, which is inconsistent. Disable it on `form_open` too, or keep the form and only set `confirm_delete` when it edits the selected profile.

VERDICT: rework

KANBAN-DONE N-17
