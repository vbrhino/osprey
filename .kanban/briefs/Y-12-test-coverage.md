# Review brief Y-12 — facet: test-coverage

You review ONE facet of card Y-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with several PCs, I want to export my connection profiles and import them elsewhere, so that I set them up once.

## Scope

- export selected profiles to a file
- optional passwords sealed with an export password
- import with preview and per-profile skip/replace/keep both
- passwords into this PC's chosen store

## Out of scope

- sync or cloud
- settings, history, favorites, AI keys

## Acceptance criteria

- [ ] test: export then import into an empty store yields equal profiles (all fields but id)
- [ ] test: the file without passwords contains no password; with passwords no password appears in plain text and a wrong export password opens nothing
- [ ] test: a tampered sealed block is rejected and changes nothing
- [ ] test: import with 'skip' leaves an existing profile untouched, 'replace' overwrites it, 'keep both' adds '<name> (2)'
- [ ] test: a read-only profile imports read-only
- [ ] kittest: export dialog with Include passwords asks the export password twice and refuses a mismatch
- [ ] kittest: importing a file with passwords into a vault store writes them to the vault; connecting needs no prompt (live SQL)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-12 review: test-coverage (round 1)

Scope: `git diff build...HEAD`. `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` are green (1562 passed, live kittest ignored).

## Findings

1. `src/store/transfer.rs:715-736`: the "keep both" AC says it adds `<name> (2)`, but the only keep-both case seeds `orders (2)` first and asserts `orders (3)`. A `free_name` that starts at 3 (`(3u32..)`), or one that always appends ` (3)`, still passes. Nothing asserts the plain `(2)` outcome the AC names. Add a case with only `orders` saved that expects `orders (2)`.
2. `src/store/transfer.rs:645-670`: the "tampered sealed block … changes nothing" test checks only that the in-memory `Bundle` keeps no password. No test shows the store is untouched. Nothing checks that, after a failed unseal, `ImportDialog::choices()` is empty or `apply` writes no row. A dialog that previewed or applied on `Err` (for example `poll_transfer_job` calling `preview_import` regardless of `opened`, `src/ui/app/transfer.rs:311-314`) would import the profiles without their passwords, and no test would fail. Add a test that drives `answer_import(Unseal(wrong))`, then `Import`, and asserts `store.profiles()` is unchanged.
3. `src/ui/app/transfer.rs:363-400` (`store_imported_passwords`): the `PasswordChange::Erase` and `Keep` branches have no test at app level. `transfer.rs:769-783` checks only the enum `apply` returns. If the wiring dropped or ignored `Erase`, the stored password would still be sent to the new host on the next connect, which is the very risk that test's comment names, and nothing would fail. Add a non-live app test: seed a password, import a replace that moves the host without a password, then assert `read_password` finds none.
4. `src/ui/app/tests/transfer.rs:116-204`: the only test of the vault write (`store_imported_passwords` vault branch, `AfterUnlock::Import`) is `#[ignore]` because the "no prompt" half needs live SQL. The vault half (passwords land under `account(new id)` after unlock) needs no server, yet it never runs in CI. If the passwords were written under the file index or under the old ids, CI would stay green. Split the vault assertion into a non-ignored kittest, and keep only the connect step live.
5. `src/store/transfer.rs:253-258` (`Choice::default_for`): this pure helper is untested. If `Exists` defaulted to `Replace`, one click on Import would silently overwrite every profile whose name already exists. Assert `default_for(Exists) == Skip` and `default_for(New) == KeepBoth`.
6. `src/store/transfer.rs:296-349` (`apply`): the doc promises "all of them or none", but nothing tests it. A failure partway through (for example a second entry that violates a constraint) is never shown to roll back the earlier rows. If `transaction.commit()` moved inside the loop, or `store.save_profile` used its own connection outside the transaction, no test would fail. The other ACs are covered.
7. `src/ui/app/transfer.rs:152-172` (`answer_export`): with "Include passwords" and a locked vault, the export must unlock first (`AfterUnlock::Export`). No test covers this path. If the `from_vault` check broke, the file would be written with every password silently missing, and the status line would be the only trace. Add an export kittest on a locked vault store.

The covered ACs (round-trip of all fields including confirm_writes, the file with no plain password, a wrong export password, a flipped tag or a moved host rejected, skip and replace, read-only over writable, and the mismatch kittest) each have a test that would fail on a plausible regression.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
