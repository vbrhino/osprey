# A-07 review — test-coverage, round 1

Ran `cargo test -q`: green. Reasoned mutations against each test.

Findings:
- src/ui/app/connection.rs:423 — the new `(None, true) if is_new` arm maps a failing `delete_password` to PASSWORD_NOT_STORED; no test drives a failing delete on a new profile. Only the message/error path is unguarded (stale entry cleared or not is covered). Minor, non-blocking.
- AC2 ("migration keeps an existing profile's password reachable"): src/store/db.rs test asserts ids survive the v3→v4 migration and are not reused, but not the keychain read via the migrated id. Id preservation is the mechanism, so it would fail if ids were renumbered; acceptable. Card text (UUID account) differs from the implementation (AUTOINCREMENT) — scope/design matter for the functional reviewer, not this facet.

Coverage check:
- AC1: `a_new_profile_without_a_password_does_not_inherit_a_stale_keychain_entry` fails if the delete arm is removed (stale password is sent) and, via the id assertion, documents the id reuse path. Edit-without-password not wiping is covered by the existing test at tests/connection.rs:655.
- Migration: `a_version_three_file_keeps_profile_ids_and_never_hands_out_a_deleted_id_again` fails without AUTOINCREMENT (6,6) and on renumbering. Version-bump tests updated.

VERDICT: accept
KANBAN-DONE A-07
