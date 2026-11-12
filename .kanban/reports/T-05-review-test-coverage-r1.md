# T-05 review — test-coverage r1

`cargo test -q`: 1258 passed, 0 failed.

AC coverage:
- One engine-carrying variant: structural (compiler-enforced). Every old `Explorer`/`OpenKey`/`OpenIndex`/`Es` test was ported to `TreeAction::Tree`, so each dispatch arm still has a test, except `Keys(Send)`.
- No `App.databases` / `App.key_kinds`: structural. `KeyTree::kind_of` is covered by `a_key_has_the_kind_its_scan_reported_until_reset` (none before scan, `Some` after, none after reset). `a_key_of_unknown_kind_is_opened_with_type` covers the fallback to `""`.
- A click on a key opens the command for its kind: `the_key_tree_lists_keys_and_a_click_opens_one_with_its_command` still passes, through the new `kind_of` path.

Findings (minor, not blocking):
- src/ui/app/connection.rs:~511 — `TreeAsk::Keys(KeyTreeAction::Send(..))` -> `send_kv` has no app-level test. The old `TreeAction::Kv` arm had none either, so this is not a regression. A bug swapping the Keys/Indices send arms would go uncaught.
- src/ui/tree.rs:70 — `Tree::databases` is new and has no direct test of the non-`Objects` -> empty branch. The selector tests (es.rs "without a database picker") only cover it indirectly. Low risk.
- Removed `a_closed_connection_takes_its_key_kinds_with_it`: the property is now structural, because the tree dies with the link. `a_key_has_the_kind_its_scan_reported_until_reset` covers `reset`. Fine.

VERDICT: accept

KANBAN-DONE T-05
