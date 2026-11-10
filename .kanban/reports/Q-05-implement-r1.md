# Q-05 — implement report (r1)

## Changed files

- `src/ui/profiles.rs` — the form extracted out of `ProfileManager`:
  - `ProfileForm { new(profile) -> Self, show(&mut self, ctx) -> Option<FormAction> }` and
    `FormAction { Save { profile, password }, Cancel }`, both with the exact signatures from
    `.kanban/architecture.md`. `FormAction` gets a hand-written `Debug` (a derived one prints the
    typed password), same rule as `ProfileAction`.
  - the form is shown as a modal (`egui::Modal::new(Id::unique("profile-form"))`): backdrop blocks
    the list, Escape or a click outside answers `Cancel`.
  - Kind selector (SQL Server / Redis) with the port following the kind: `default_port` /
    `switched_port` (`pub(crate)`), 1433 ↔ 6379 only while the port is still the old default.
  - colour: `egui::color_picker::color_edit_button_srgb` on the profile's `[u8; 3]`, a `Default`
    button clearing it, and a `theme::pill` preview in `profile_color`.
  - Redis labels `Database index` (hint `0`) and `User (ACL, optional)`; `Trust server certificate`
    and `Encrypt connection` stay.
  - `environment_color` on the fixed palette (local `#8a8f98`, dev `#3fb950`, tst `#e3b341`,
    acc `#f0883e`, prod `#f85149`) and `profile_color` (profile colour, else environment).
  - `ProfileManager` keeps its public API; New/Edit open a `ProfileForm` and `FormAction::Save`
    becomes `ProfileAction::Save`. The list rows now carry `profile_color` instead of the raw
    environment colour.
  - the delete question moved from the form to the list panel (`confirm_delete: Option<i64>`),
    because `ProfileForm::new` takes only the profile.
  - tests: kept the manager tests that still hold, added palette (exact hex), `profile_color` both
    ways, port-switch helper, Kind selector end-to-end (combo → Redis → port 6379), Redis labels
    both kinds, `Default` clears the colour, pill preview (picked vs environment), picked colour
    saved, Redis database refused/saved. Dropped `delete_confirms_on_the_open_form_and_keeps_its_fields`
    and `delete_stays_off_while_another_profiles_form_is_open`: the form no longer carries the
    question, and behind a modal backdrop a disabled button can no longer be told apart from an
    intercepted click. Added `the_form_covers_the_list_it_came_from` for the modality.
- `src/ui/connect.rs` — `validate(kind: Kind, cfg: &ConnConfig)`: Redis needs no user (empty = the
  default ACL user) and its database must be empty or a number 0–15; SQL Server keeps the user rule
  and is not checked as an index. Tests updated for the kind, plus the two new rules.
- `src/ui/app/tests/connection.rs` — **outside the stated boundary, forced by the palette AC**: the
  bar-text test asserted white text on the old dev/prod greens and reds; with the new palette
  `bar_text` picks dark text for all five environments, so the test now asserts that. No production
  code in `src/ui/app/` changed.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings, `644 passed; 0 failed; 5 ignored` (lib), integration suites ok
(the 43 live-target tests stay ignored as before).

Committed on `kanban/Q-05`: `f5285ea Q-05: profile form with kind, colour and a modal window`.
Not pushed.

## Left open

- Architecture says "modal `egui::Window`"; egui 0.37 removed `Window::modal`, so the form uses
  `egui::Modal` (the same container `ui/run_gate.rs` already uses). Judgement call for the
  architecture review.
- `connect::validate` now takes a `Kind`. Only `ui/profiles.rs` calls it today; when Q-23 connects
  Redis it gets the same check for free.
- The Redis database is stored as text in `cfg.database` (the column is shared with the SQL
  database name); `kv::protocol::KvConfig::from_conn` (Q-23) parses it. Values are not trimmed on
  save, only validated trimmed.
- The AI checkbox stays visible for Redis profiles although AI is off for Redis tabs this round —
  not in the acceptance criteria, left for the card that turns it off.
- Test helpers feed `predicted_dt: 0.1` and settle a few frames after opening the form: egui fades
  a new area in, so its first frames draw translucent and a popup needs a frame to size itself.

KANBAN-DONE Q-05
