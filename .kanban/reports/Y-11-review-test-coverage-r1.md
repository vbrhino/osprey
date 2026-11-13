# Y-11 review — test-coverage (r1)

`cargo test -q` passes.

Findings:

- src/ui/password_prompt.rs:84-87 (tests in src/ui/app/tests/passwords.rs:517-590) — no test drives checkbox → `PromptAction::Connect(_, save)`. Every save test calls `answer_password(PromptAction::Connect(.., save))` directly. A bug such as `save` not wired into the action, `save` defaulting to false, or the `store.is_some() && save` guard being dropped would pass all tests. Only the checked state of the rendered box is asserted (`toggled`, line ~571). Add one kittest: type a password, press Connect with the box left checked, assert `save_when_open` holds the id. Add one with the box clicked off, assert it does not.
- src/ui/app/tests/passwords.rs:544-562 — the "unchecked" case never goes through the UI (same cause as above), so the "Save unchecked" criterion is covered only at the `answer_password` level.
- src/ui/app/passwords.rs:205-209 / src/ui/app/connection.rs:238-248 — saving to a locked vault (`write_password` → `ask_unlock(AfterUnlock::Save)`) after connect is untested. `vault_app` always unlocks first. Scope says "locked vault unlocked once per session"; a regression there (the unlock modal re-asking, or the save lost after unlock) is not caught.
- src/ui/app/passwords.rs:186-192 (`save_offer`) — only Vault and Session are tested. The `Os` → "OS keychain" branch and a keychain write failure are untested. The `Err` → `profile_error` path in `save_typed_password` is also untested.
- src/ui/app/tests/passwords.rs:578-590 (`three_profiles_in_a_row_unlock_the_vault_once`) — weak. It only checks that `secrets.unlock` stays `None` after `Connect`. It never reaches a connect or a prompt, so it would not catch a modal reappearing through the prompt or save path. It overlaps existing unlock tests.
- Acceptance criterion 1 asks for "live SQL"; the tests fake `Event::Connected`. The risk is that the real connect path never reaches `save_typed_password`. The event handler at events.rs:229 is covered by the fake event, so this is acceptable only if the live-SQL criterion is verified elsewhere.

VERDICT: rework

KANBAN-DONE Y-11
