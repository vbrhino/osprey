# N-17 review — test-coverage (r3)

Scope: `git diff build...HEAD` (`b5a039e`, `66df61b`, `6e94327`), `src/ui/profiles.rs`. `cargo fmt --check` clean, clippy clean, `cargo test --lib profiles` 23 passed, stable over 3 runs.

r2 findings resolved:
- `connect_asks_for_the_selected_profile`: two profiles, the second one selected. It fails if `Connect` takes the first profile or acts with nothing selected.
- `a_double_click_on_a_row_connects_it`: the first click must return `None` and the second `Connect`. It fails on a dropped `double_clicked()` branch and on connecting with a single click.
- `delete_confirms_on_the_open_form_and_keeps_its_fields`: fails if `ask_delete` rebuilds the form (the edited name is lost).
- `delete_stays_off_while_another_profiles_form_is_open`: fails if the `form_on_selection` guard is dropped (the New form would get `confirm_delete`).

Every AC with behaviour beyond drawing now has a test that fails when that behaviour breaks. AC2's row layout and AC8's `set_error` text are drawing only, so they are exempt. No new findings.

VERDICT: accept
KANBAN-DONE N-17
