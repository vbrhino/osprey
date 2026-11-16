# Y-32 — implement report (r2)

Rework after the r1 reviews (architecture: accept, code-guidelines: accept, test-coverage: rework).
Branch `kanban/Y-32`, commit `a02e94e`.

## What changed

| File | Change |
|---|---|
| `src/ui/app/connection.rs` | `open_connection` split: the password lookup stays there, the opening moved to `open_with_password(profile, password)`. `reconnect_at_start` now reads the password **once** per profile and hands it to `open_with_password` (architecture note: two keychain reads per profile at start, and a keychain that asks for consent could ask twice). `password_is_stored` is gone; the reconnect matches on `Lookup::Found(Some(_))` directly, `Auth::None` opens without a read. |
| `src/ui/app/tests/reconnect.rs` | + `a_reconnect_skips_an_id_whose_profile_is_gone_and_opens_the_ones_after_it` (finding 3). The restart test now also carries an `Auth::None` profile with nothing stored, asserting it reconnects once (finding 2). The failing-reconnect test runs the window's frames (`egui_kittest` harness, 8 steps) before asserting one `Connect` and no second thread (finding 5). |
| `src/ui/app/tests/readonly_default.rs` | Split into three tests (finding 4): `pointing_a_new_profile_at_production_ticks_read_only_again`, `unticking_read_only_after_production_saves_the_profile_writable`, and the new `pointing_a_saved_profile_at_production_leaves_its_read_only_choice_alone` — a saved writable **non-prod** profile switched to prod, Read only stays unticked (finding 1). Field typing no longer counts text inputs: `field_index` finds the input drawn on the row of its label, so a form reorder does not break it. |

No behaviour change beyond the single password read; no other file touched.

## Review findings

- **1 (real gap)** — fixed, and verified: deleting the `self.profile.id.is_none()` guard in
  `src/ui/profiles.rs` now fails exactly `pointing_a_saved_profile_at_production_leaves_its_read_only_choice_alone`.
- **2** — fixed; `NO_CREDENTIALS` (5104, `Auth::None`, no stored password) is in the reopened list.
- **3** — fixed; verified: turning the `continue` for a missing profile into `break` fails the new test.
- **4** — fixed (three tests, label-row field lookup).
- **5** — taken: the frames after the failure are now real window frames before the "tried once" assert.
- Architecture's double keychain read — fixed as above. Code-guidelines' blank-line note: matches the
  neighbouring functions, left as it is.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — fmt clean, clippy clean, 1728 lib tests + 3 + 3 + 2 + 7 + 16 integration tests pass, 0 failed.

Live SQL suite (not required — the card touches no query) run again because the connect path was
split: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test
--test live -- --ignored --test-threads=1` → 108 passed, 0 failed. The release-only sort test stays
`#[ignore]`d and was not touched.

## Left open

- The skip rule still follows the card's acceptance criterion (a profile with no stored password is
  not reopened) rather than the brief's "would prompt" wording: for the OS keychain a missing entry
  does not prompt, it yields an empty password. Unchanged from r1, called out there.
- `open_profiles` is still written on exit only, as the brief says; a window killed without an exit
  keeps its tabs but not its connections.

KANBAN-DONE Y-32
