# Y-02 review — test-coverage, round 2

Scope: `git diff build...HEAD` (2c296da, 13f1b81, 7a48186). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (lib 1503 passed, 5 ignored).

Each of the 10 round-1 findings now has a test that fails on the bug it names:
- the Welcome Debug test types a master password into the dialog;
- first start runs through `App::with_env`, with negative cases;
- the upgrade move from the keychain;
- `erase_on_unlock`;
- saving while the vault is locked;
- reset;
- `answer_change_master` followed by a write;
- the session store;
- leaving a locked vault;
- unknown `secret_store` text, and passes/lanes of 0 or 17.

Every acceptance criterion has a test that fails on the bug it names.

## Findings (minor, not blocking)

1. `src/ui/app/paused.rs` (7a48186) — the row-count connection now reads its password through `read_password`, and no test covers it with the `vault` store. Revert it to `(self.keychain.password)` and nothing fails: with the vault chosen, the count would connect with an empty password and the count would quietly go missing. Test: vault store, unlocked vault holding the profile's password, paused run → the count worker gets that password; with a locked vault, no count connection.

2. `src/ui/app/passwords.rs:330-335, 353` — switching into an existing vault with the wrong master password (`Purpose::Switch` → `Err`) should keep the welcome dialog open with the error. Untested: if the error closed the dialog, the user would get no feedback and the store would stay unchanged.

3. `src/ui/app/passwords.rs:321` — if the derivation thread ends without sending a result (`Disconnected` → `DERIVE_STOPPED`), nothing tests it. Low risk.

No test moves key derivation off the UI thread: a synchronous `derive` would pass every test. Such a test would be hard to write well; I note this for the architecture facet, not as a finding here.

VERDICT: accept
KANBAN-DONE Y-02
