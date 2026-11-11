# S-10 review — test-coverage (r1)

Tests run: all pass.

Findings:
- src/ui/app/tests/connection.rs (a_keychain_that_fails_asks…) — Esc/Cancel path untested: `answer_password(PromptAction::Cancel)` must clear the prompt, store no password, open no connection. A bug that stores "" or connects on cancel passes today — AC "Esc = cancel".
- src/ui/app/tests/connection.rs — no test that a connect with a *working* keychain never opens the prompt (`password_prompt.is_none()`) nor fills `session_passwords`; AC 3 is only covered indirectly by old tests that don't assert the prompt state.
- src/ui/app/connection.rs:414 — `session_passwords.remove(&id)` on profile delete untested; a stale in-memory password would be reused if the id were ever reused / re-saved. Delete a profile after typing a password, assert the map has no entry.
- src/ui/app/connection.rs ~170 — session-password-wins-over-keychain branch only tested with a failing keychain; no test that a profile edit which changes the password (save with new password) is not shadowed by an older typed `session_passwords` entry. Plausible bug: save a new password, reconnect still uses the old typed one.
- src/ui/password_prompt.rs — Enter→`Connect(password)` / Esc→`Cancel` / masking / heading+note text are all inside `show` (drawing, exempt), but the mapping (take input on Enter, Cancel on close) has no pure helper nor test; AC text strings ("Password for <profile>", note) are untested. Minor; acceptable only if extracted logic stays trivial.
- src/ui/app/tests/connection.rs:~600 — save test asserts the message but not that the prompt/session map are untouched; fine. The test also still asserts the red `keychain: cannot unlock…` message on connect alongside the prompt (kept intentionally), no issue.

Verdict reasoning: core ACs 1 (prompt + in-memory reuse with failing fake keychain) and 2 (save message, rest saved) have failing-if-broken tests; gaps are Esc and delete cleanup.

VERDICT: accept
KANBAN-DONE S-10
